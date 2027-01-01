# DP-14 · Room booking by date

**Combines:** lessons [01 — estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [06 — databases](../01-fundamentals/06_databases_in_system_design.md), [08 — consistency](../01-fundamentals/08_consistency_cap_and_consensus.md), [10 — API design](../01-fundamentals/10_api_design.md) and [19 — IDs and clocks](../01-fundamentals/19_unique_ids_and_clocks.md) · Full design problem · Difficulty: medium · ~60 min · updated: 2027-01-02 · [how to use the assignments](assignments.md)

**Prompt.** Design a site like Airbnb. Hosts offer homes. Guests type a place, two dates and the number of people, look at a map with free homes and prices, and book one.

- **8 million homes** in all countries. About 20 % of their nights are sold, in popular towns many more.
- **150 million searches per day**, 400,000 bookings per day, four nights on average.
- A host sets a price for each night, blocks nights, and can offer the same home on other sites too.

Targets:
- **No night is sold twice.**
- A search for a large city answers in less than 500 ms, and it may be up to a minute old.
- The guest sees the **final price** before the payment, and that is what they pay.
- Dates mean the same for a guest in Tokyo and a host in Lisbon.

Out of scope: the inside of the payment provider ([case study 11](../02-case-studies/11_payment_system.md)), reviews, messages, checking photos and identities.

**Deliver** (the minutes are a suggestion):
- requirements and estimates (10 min);
- API, data model and one diagram (15 min);
- deep dives: (a) never twice, (b) search with free dates, (c) from the click to the confirmed booking (25 min);
- time zones, failure modes and trade-offs (10 min).

## Rubric

**Basics**

- [ ] Sees that there are few bookings (12 per second at peak) and many searches (4,500 per second).
- [ ] Separates search (fast, may be a little old) from booking (exact).
- [ ] Describes a stay as a range of **nights**, so that one guest can leave on the day on which the next one comes.
- [ ] Checks the nights again at the moment of booking.

**Solid**

- [ ] Names a database rule that makes double booking impossible, not only a check in the program.
- [ ] Filters by place first, then by dates, then by the rest.
- [ ] Holds the nights while the guest pays, and frees them without a manual step.
- [ ] Gives the price a limited life, for example 30 minutes, and stores what was promised.

**Strong**

- [ ] Explains why locking the *found* rows doesn't help: the dangerous booking isn't there yet.
- [ ] Keeps the calendars of all homes in memory, and calculates the size.
- [ ] Stores dates without a time zone, and points in time with one. Knows which is which.
- [ ] Says openly that a calendar shared with another site can't be exact, and what to do about it.

## Hints

<details><summary>Hint 1 — a nudge</summary>

DP-05 sold seats: one row per seat, one state. What is the "seat" here? What exactly is sold?
</details>

<details><summary>Hint 2 — two bookings in the same second</summary>

Ana wants 10 to 13 March, Chloe wants 8 to 11 March. Both programs look for overlapping bookings and find none. Then both write. Which two rows would have to collide so that the database can notice it?
</details>

<details><summary>Hint 3 — dates for 20,000 homes</summary>

A year has 365 nights, and each one is either free or taken. How many bytes is that per home? And for 8 million homes?
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average)

| Question | Calculation | Result |
|---|---|---|
| Searches | 150 M ÷ 10⁵ s, × 3 | 1,500/s, **4,500/s at peak** |
| Bookings | 400,000 ÷ 10⁵ s, × 3 | 4/s, **12/s at peak** |
| Nights sold per year | 400,000 × 4 × 365 | 580 million, 20 % of all nights |
| Rows, one per sold night | 580 M × 100 bytes | 58 GB per year |
| All calendars as bits, one year ahead | 8 M × 365 ÷ 8 bytes | **365 MB** |
| All prices, one year ahead | 8 M × 365 × 4 bytes | 12 GB |

*What the numbers decide:* twelve bookings per second are nothing. One relational database with a standby can handle them, and we can afford the strictest rules there. All the load is in the search, and everything that a search needs fits into the memory of one server. So we make many equal search servers.

**2. API**

| Call | Notes |
|---|---|
| `GET /search?area=…&arrival=2027-03-03&departure=2027-03-08&guests=2` | dates without time and zone; the answer contains total prices |
| `GET /homes/{id}/quote?arrival=…&departure=…` | the exact price, with a `quote_id` that is valid for 30 minutes |
| `POST /bookings {quote_id, payment_token}` + `Idempotency-Key` | `201` with state `held`, or `409`: a night is gone |
| `GET /bookings/{id}` | `held`, `confirmed`, `declined`, `cancelled` |
| `PUT /homes/{id}/calendar` | the host blocks nights or changes prices |

**3. Data model** (partition key = `home_id`, if one database is ever too small)

- `homes(home_id, host_id, position, time_zone, guests, rules)`
- **`nights(home_id, night, booking_id, state, held_until)`, primary key `(home_id, night)`**, one row per night that is *not* free
- `prices(home_id, night, price)`
- `quotes(quote_id, home_id, arrival, departure, total, valid_until)`
- `bookings(booking_id, home_id, guest_id, arrival, departure, total, state)`

**4. High-level design**

```mermaid
flowchart TD
    G["Guest"] -->|"search"| S["Search servers<br/>calendars and prices<br/>in memory"]
    G -->|"quote, book"| B["Booking service"]
    H["Host"] -->|"block, price"| B
    B --> DB[("Booking database<br/>nights, bookings")]
    B --> PAY["Payment provider"]
    DB -->|"changes"| ST["Stream"]
    ST --> S
    ST --> N["Messages to<br/>guest and host"]
    X["Calendars of<br/>other sites"] <-->|"every few hours"| B
```

*Reading the diagram:* the left way is fast and may be wrong for a few seconds. The right way is exact. The stream connects them: each change of a night arrives at all search servers after one or two seconds.

**5. Deep dive: never twice**

The simple program asks "is there a booking that overlaps?" and then writes. Two guests can do this at the same time, and both find nothing. Locking doesn't help in an obvious way either: you can only lock rows that exist, and the booking of the other guest doesn't exist yet. This is the same error as the lost match in [DP-11](DP-11_dating_app.md).

The trick is to make the thing that is sold **a row of its own**. We don't sell stays, we sell nights. With the primary key `(home_id, night)` the database refuses a second row for the same night, whatever the program does. The first part of this program shows it. The second part belongs to section 6:

```python
import random
import sqlite3

# 1. Booking: one row per night. The primary key allows each night only once.
db = sqlite3.connect(":memory:", isolation_level=None)
db.execute("CREATE TABLE nights (home INT, night INT, booking TEXT, PRIMARY KEY (home, night))")


def book(booking, home, arrival, departure):
    try:
        db.execute("BEGIN")
        db.executemany("INSERT INTO nights VALUES (?, ?, ?)", [(home, n, booking) for n in range(arrival, departure)])
        db.execute("COMMIT")
        return "booked"
    except sqlite3.IntegrityError:                          # one of the nights is taken: undo all rows
        db.execute("ROLLBACK")
        return "refused"


for booking, arrival, departure in [("Ana", 10, 13), ("Ben", 13, 15), ("Chloe", 8, 11), ("Dev", 8, 10)]:
    print(f"{booking:<6} nights {arrival} to {departure - 1}: {book(booking, 7, arrival, departure)}")
print("nights taken:", [night for night, in db.execute("SELECT night FROM nights ORDER BY night")])


# 2. Search: the calendar of a home is one number. Bit n is 1 if night n is taken.
def is_free(taken, arrival, nights):
    return (taken >> arrival) & ((1 << nights) - 1) == 0


def arrivals(taken, nights, first, last):
    """All days from first to last on which a stay of this length could begin."""
    run = free = ~taken
    for n in range(1, nights):
        run &= free >> n                                    # bit d stays 1 only if night d + n is free too
    return [day for day in range(first, last + 1) if (run >> day) & 1]


rng, homes = random.Random(14), []
for _ in range(5_000):
    taken = 0
    for _ in range(50):                                     # 50 attempts to add a stay of 2 to 7 nights
        day, nights = rng.randrange(365), rng.randint(2, 7)
        if is_free(taken, day, nights):
            taken |= ((1 << nights) - 1) << day
    homes.append(taken)

for taken in homes:                                         # the trick against the simple way, for March
    assert arrivals(taken, 5, 59, 89) == [d for d in range(59, 90) if is_free(taken, d, 5)]
exact = sum(is_free(taken, 61, 5) for taken in homes)
flexible = sum(bool(arrivals(taken, 5, 59, 89)) for taken in homes)
print(f"{sum(t.bit_count() for t in homes) / len(homes) / 365:.0%} of all nights are taken")
print(f"5 nights from 3 March: {exact:,} of 5,000 homes are free; any 5 nights in March: {flexible:,}")
```

```text
Ana    nights 10 to 12: booked
Ben    nights 13 to 14: booked
Chloe  nights 8 to 10: refused
Dev    nights 8 to 9: booked
nights taken: [8, 9, 10, 11, 12, 13, 14]
38% of all nights are taken
5 nights from 3 March: 1,825 of 5,000 homes are free; any 5 nights in March: 4,920
```

*What just happened in part 1:* Ana has the nights 10, 11 and 12 and leaves on day 13. Ben comes on day 13, and that's fine, because the *night* 13 is free. Chloe wants the nights 8 to 10. Her rows for 8 and 9 were written already when the row for 10 was refused, and the rollback removed them. Dev can have 8 and 9.

PostgreSQL offers a second way: one row per *booking*, and a rule that forbids overlapping date ranges for the same home. Its [manual](https://www.postgresql.org/docs/current/rangetypes.html#RANGETYPES-CONSTRAINT) uses exactly our example:

```sql
CREATE EXTENSION btree_gist;
ALTER TABLE bookings ADD EXCLUDE USING gist
    (home_id WITH =, daterange(arrival, departure) WITH &&) WHERE (state IN ('held', 'confirmed'));
```

`daterange(arrival, departure)` contains the first day and not the last one, so the change of guests on one day works here too. I prefer the rows per night, because they work in every database, and the host's blocked nights and the prices have the same form.

**6. Deep dive: search with free dates**

The order of the filters decides the cost:

1. **Place:** the cells of the map that the guest sees ([case study 10](../02-case-studies/10_ride_sharing_and_geospatial.md)). From 8 million homes to perhaps 20,000.
2. **Dates:** is each night free? In a database that would be 20,000 questions. In memory it's one operation per home: the calendar is a number with 365 bits, shift it and compare with five ones. 20,000 of them take a few milliseconds, also in Python.
3. **Guests, price, kitchen, …:** 3,000 remain.
4. **Order** the 3,000, show the best 20, and a selection on the map.

*What just happened in part 2:* in our model town, a popular one, 38 % of the nights are taken. For five nights from 3 March, 1,825 of 5,000 homes are free. That's only 37 %, although 62 % of the nights are free, because all five must be free *together*. If the guest accepts any five nights in March, 4,920 homes have an offer. So the button "my dates are flexible" is worth more than any improvement of the ranking. The function `arrivals` finds these days without looking at each night of each date: it lays the calendar over itself, moved by one, two, three and four nights.

The search may be a minute old, so a home can be gone when the guest clicks. That's allowed. What isn't allowed is that this is noticed only after the payment.

**7. Deep dive: from the click to the booking**

1. **Quote.** The server calculates the total from the prices of the nights, the cleaning fee and the taxes, and stores it with a time limit. If the host raises the price a minute later, this guest pays the old one.
2. **Hold.** One transaction writes the nights with the state `held` and `held_until = now + 15 minutes`. Expired holds of these nights are deleted in the same transaction, so nothing depends on a cleaning job.
3. **Payment.** Ask the provider to *reserve* the money, with an idempotency key.
4. **Confirm.** Change `held` to `confirmed` only if the hold is still ours. If the payment came too late and the nights are gone, release the money. The details are in [DP-05](DP-05_ticket_booking_ticketmaster.md).
5. The host gets the money one day after the arrival. Until then it's easy to give it back.

**Some hosts want to say yes or no.** Then the guest sends a *request*, and the host has 24 hours. Should the nights be blocked during this time? If yes, one guest with ten requests blocks ten homes for a day. So: don't block. Several guests may ask for the same nights. When the host accepts one, step 2 happens, and the others get a friendly refusal.

**8. Which time?**

Two different things are called "time" here:

- **A night is a date in the calendar of the home.** `2027-03-03` stays `2027-03-03`, wherever the guest is. Store it as a date, without a time and without a zone. If you save it as "midnight in UTC", a guest in Tokyo sees a different day than a host in Lisbon.
- **A deadline is a point in time.** "Free cancellation until 48 hours before the arrival at 15:00" must be calculated: local date + 15:00 + time zone of the home → a point in UTC. Store the *name* of the zone (`Europe/Lisbon`) and not "+0", because the clocks change in March. Governments also change such rules with little notice, so calculate the deadline again when the rules are updated.

**9. Failure modes**

| What breaks | What people see | Reaction |
|---|---|---|
| a search server has old data | a home that is gone | the quote says so; the server is taken out if its stream is more than 2 minutes behind |
| the booking database changes its leader | no booking for some seconds | repeat with the same idempotency key; the search works on |
| the payment provider is silent | "we're checking your payment" | ask for the state of the payment; extend the hold once |
| the calendar of another site is wrong | two guests at the door | see below |

**The same home on two sites.** Sites exchange calendars as files in the [iCalendar format](https://www.rfc-editor.org/rfc/rfc5545), and each one loads the file of the other from time to time. Between two loads, both can sell the same night. No database rule helps, because there are two databases. So be honest: load more often for homes with many bookings, load the file once more at the moment of booking, tell the host about the risk, and have a team and money for the guest who stands in front of a closed door.

**10. Trade-offs**

| Decision | Alternative | When you would switch |
|---|---|---|
| one row per night | one row per stay, with a rule against overlaps | bookings by the hour or minute, for example meeting rooms |
| calendars in memory | ask the database | a few thousand homes in total |
| search may be a minute old | always exact | never; the booking checks again |
| nights aren't blocked by a request | block for 24 hours | hosts who answer within minutes |
</details>

## Follow-up questions

**1. Now hotels join. A hotel has 30 identical double rooms. What changes?**

<details><summary>Answer</summary>

Nobody books room 214, they book "a double room". So the thing that is sold is a *number* per night: `rooms(hotel, type, night, left)`. Booking means: for each night `UPDATE … SET left = left - 1 WHERE left > 0`, all in one transaction. If one of the updates changes 0 rows, roll back. All programs must go through the nights in the same order, by date, otherwise two bookings can wait for each other for ever (a deadlock). In the search, one bit per night isn't enough any more, so I store the number left, one byte per night. Hotels also sell a few rooms more than they have, because some guests never come. Then the limit is a decision of the hotel and not zero.
</details>

**2. A host cancels two days before the arrival. What does the system do?**

<details><summary>Answer</summary>

First the guest: a message at once, all the money back, and similar homes that are free for the same nights. This is a normal search with the old booking as the filter. Then the nights: I don't simply set them free. Otherwise a host could cancel a cheap booking and sell the same nights again at a higher price. They stay blocked for this home. The booking keeps its row with the state `cancelled`, with who did it and when, because support and accounting need the history. And the host pays a fee, which grows when the arrival is near.
</details>

**3. A home has many free nights, but it never appears in the search. Where do you look?**

<details><summary>Answer</summary>

I follow the filters in their order and ask at each step whether the home is still in. The position could be wrong, so that it lies in the sea. Then the rules of the host: "at least seven nights" makes each gap of five nights useless. Free nights can also be scattered: with every third night taken, 67 % are free, and no stay of three nights fits. Then the stream: does the search server have the same calendar as the database? And finally the order: the home is in the result, but on page 40. I'd build a tool that shows this way for one home and one search, because hosts will ask this question every day.
</details>

## More practice

- [PostgreSQL — range types](https://www.postgresql.org/docs/current/rangetypes.html) — date ranges, `&&` for "overlap", and rules against overlaps.
- [DP-05 — Ticket booking](DP-05_ticket_booking_ticketmaster.md) — one evening, one stadium, two million people: the other extreme of the same problem.
- [Low-level design 06 — ticket booking](../04-low-level-design/06_ticket_booking_with_threads.ipynb) — holds, time limits and races in code.
- [DSA 18 — intervals and sweep line](../../08-dsa/18_intervals_and_sweep_line.ipynb) — when do two intervals overlap, and how many at the same time?
