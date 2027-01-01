# DP-05 · Ticket booking (Ticketmaster)

**Combines:** lessons [01 — estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [05 — CDN](../01-fundamentals/05_cdn_and_edge.md), [08 — consistency](../01-fundamentals/08_consistency_cap_and_consensus.md), [09 — queues](../01-fundamentals/09_message_queues_and_streaming.md), [10 — API design](../01-fundamentals/10_api_design.md) and [12 — resilience](../01-fundamentals/12_resilience_patterns.md) · Full design problem · Difficulty: medium · ~60 min · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** Design a site that sells tickets for concerts and sports. Customers look at an event, choose exact seats on a map, and pay. While somebody pays, the seats are **held** (reserved for a short time), so that nobody else can take them.

A normal day: assume 100,000 events on sale with 5,000 seats each on average, 20 million page views and 500,000 tickets sold, 2.5 per order.

The hard day: a stadium with **60,000 seats** goes on sale at 10:00. **2 million people** open the page within one minute. A customer may buy at most 4 tickets.

Targets:
- **Correct:** a seat is never sold twice. This has priority over everything else.
- **Hold:** 10 minutes. After that, unpaid seats become free without manual work.
- **Seat map:** at most 5 seconds old.
- **Fair:** a faster connection or 20 open tabs give no advantage.
- **Isolated:** customers of the other 99,999 events notice nothing.
- **Payment:** done by an external provider. It accepts **50 payments per second** from us, usually answers in 2 seconds, and sometimes does not answer at all.

Out of scope: prices, resale, recommendations, and the inside of the payment provider ([case study 11 — payment system](../02-case-studies/11_payment_system.md)).

**Deliver** (in this order; the minutes are a suggestion):
- requirements, and the questions you would ask (5 min);
- estimates for the normal day and for the hard day (8 min);
- API and data model (10 min);
- one diagram (7 min);
- deep dives: (a) holding seats without double booking, (b) the waiting room, (c) a payment that is late or never answers (20 min);
- failure modes and trade-offs (10 min).

## Rubric

**Basics**

- [ ] Separates the two loads: about 6 orders/s at the normal peak, and about 33,000 arrivals/s in the first minute of the big sale.
- [ ] Has an explicit state for every seat (free, held, sold) and says which system holds the truth.
- [ ] Holds several seats as all-or-nothing, in one transaction.
- [ ] Treats the seat map as a hint that may be old, and the hold as the real check.

**Solid**

- [ ] Makes the hold **atomic** (one step that can't be interrupted) and names the mechanism: conditional update, row lock or unique constraint.
- [ ] Holds expire correctly even if the cleanup job is dead.
- [ ] Puts a waiting room in front of the shop and computes the admission rate from the slowest part, the payment provider.
- [ ] Serves the waiting page and its position from the CDN, so 2 million waiting people cost almost nothing.
- [ ] Uses an idempotency key for the payment, and never treats a timeout as "failed".

**Strong**

- [ ] Handles "the payment succeeded after the hold ended" without selling twice and without keeping money for nothing.
- [ ] Explains fairness: one place per account, random order for early arrivals, a ticket limit that the database enforces.
- [ ] Protects the other events from the big sale with separate capacity, and says what customers see when a part fails.

## Hints

<details><summary>Hint 1 — a nudge</summary>

How many orders does it take to sell 60,000 seats? Which share of the 2 million visitors can buy anything? What does the design owe to the others?
</details>

<details><summary>Hint 2 — the hold</summary>

Two people click the same seat in the same millisecond. "Read the status, then write it" fails. Can one single statement check *and* change the seat, and tell you whether it worked?
</details>

<details><summary>Hint 3 — the door</summary>

The provider accepts 50 payments per second, and perhaps half of the admitted people buy. So how many may enter per second? And how can 2 million browsers learn their position without asking your servers?
</details>

<details><summary>Hint 4 — the key idea for payments</summary>

A card payment can be split: **authorise** (the bank reserves the money) and **capture** (the money moves). What must happen between the two?
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average)

| Question | Calculation | Result |
|---|---|---|
| Normal page views | 20 M ÷ 10⁵ s × 3 | 600/s at peak |
| Normal orders | 500,000 ÷ 2.5 = 200,000 per day | 2/s, 6/s at peak |
| Seat rows | 100,000 events × 5,000 × 100 bytes | 50 GB |
| Orders stored | 200,000 × 1 KB × 365 | 73 GB per year |
| Arrivals, hard day | 2 M ÷ 60 s | 33,000/s |
| Orders in the big sale | 60,000 ÷ 2.5 | 24,000, so 1.2 % of the visitors |
| Shortest possible sale | 24,000 ÷ 50 payments/s | 480 s = 8 minutes |

*What the numbers decide:* data and normal traffic fit on one relational database with a standby. The hard day is a **crowd** problem: 98.8 % of the visitors can't buy, and must be told so cheaply.

**2. API**

- `GET /events/{id}/seatmap` → sections and seat states, from the CDN
- `POST /events/{id}/holds` with `{seat_ids}` → `201 {hold_id, expires_at}`, or `409` with the seats that are gone
- `DELETE /holds/{id}` → give the seats back
- `POST /orders` with `{hold_id, payment_token}` and the header `Idempotency-Key` → `202 {order_id, status: "PAYING"}`
- `GET /orders/{id}` → status

During a big sale, `holds` and `orders` also need an **admission token**: a signed text that proves "this account may enter event E until 10:25".

**3. Data model** (relational, partitioned by `event_id`)

- `seats(event_id, seat_id, status, hold_id, held_until, order_id)`, primary key `(event_id, seat_id)`
- `holds(hold_id, event_id, account_id, expires_at)`
- `orders(order_id, hold_id UNIQUE, account_id, status, amount, payment_ref)`
- `purchase_limits(event_id, account_id, tickets)`, checked and raised in the same transaction as the hold, lowered when a hold ends
- `outbox(…)` for events such as "order confirmed" ([lesson 09](../01-fundamentals/09_message_queues_and_streaming.md))

All rows of one sale are in one partition, so a hold is one local transaction.

**4. High-level design**

```mermaid
flowchart TD
    U["Browser"] --> CDN["CDN<br/>waiting page, seat map"]
    CDN --> G["Gate at the edge<br/>checks admission token"]
    G -->|"admitted, 100/s"| B["Booking service<br/>own pool for the big sale"]
    AC["Admission controller"] -->|"now-serving value"| CDN
    B --> DB[("Booking database<br/>seats, holds, orders")]
    DB --> M["Map builder<br/>every second"]
    M -->|"15 KB snapshot"| CDN
    B --> P["Payment worker"]
    P --> X["Payment provider<br/>50 per second"]
    DB --> Q["Queue<br/>fed by the outbox"]
    Q --> T["Tickets, e-mail"]
    M -->|"free seats, buyers"| AC
```

*Reading the diagram:* the crowd stays at the top, at the CDN. Only 100 people per second pass the gate and reach the database. The big sale gets its own app servers and its own database node, so the other events don't feel it. Partitioning by event makes that move easy.

**5. Deep dive: holding seats**

| Option | Good | Problem |
|---|---|---|
| Read, then write | simple | two buyers both read "free" |
| Lock with expiry in Redis (`SET NX EX`) | fast, expires alone | a second truth beside the database; a failover can lose a fresh lock |
| **Conditional update in the database** | one truth, one transaction | needs a database write per attempt |

Decision: the conditional update.

```sql
UPDATE seats
SET status = 'held', hold_id = :h, held_until = now() + interval '10 minutes'
WHERE event_id = :e AND seat_id IN (:a, :b)
  AND (status = 'free' OR (status = 'held' AND held_until < now()));
```

If the number of changed rows is smaller than the number of seats, roll back and answer `409`. Of two simultaneous buyers, the second one waits for the first; [PostgreSQL then checks the condition again](https://www.postgresql.org/docs/current/transaction-iso.html) on the new row and changes nothing. Lock the seats in a fixed order (`SELECT … ORDER BY seat_id FOR UPDATE` first), otherwise two buyers with overlapping seats can block each other (a deadlock). The same problem inside one program, with threads and locks: [low-level design 06](../04-low-level-design/06_ticket_booking_with_threads.ipynb).

In the last line, an expired hold counts as free. So **correctness does not depend on a cleanup job**. A sweeper (a small job that runs every few seconds) only refreshes the map and the purchase limits.

Load: 100 people/s × 3 attempts = 300 holds/s, plus 50 orders/s with a few writes each. One node can do a few thousand writes/s.

**6. Deep dive: the waiting room**

- **Rate.** The provider takes 50 payments/s. If half of the admitted people buy, admit **100 per second**. With about 5 minutes per visit, 100 × 300 s = **30,000 people** are inside (Little's law). At one request every 5 s they send 6,000 requests/s: 10 app servers at 600/s each.
- **Order.** Everybody who arrives before 10:00 gets a random place, computed as a keyed hash of event and account. More tabs give the same place. Later arrivals line up behind them. Cloudflare's product has the same idea, a [shuffle at event start](https://developers.cloudflare.com/waiting-room/additional-options/create-events/).
- **Position.** 2 million browsers asking every 30 s are 67,000 requests/s, or 111 app servers just to say "please wait". Instead, publish one small file, "now serving: 48,200", with a cache time of 5 s. Each browser compares it with its own number. With 200 CDN locations, the origin gets 40 requests/s.
- **Control.** The admission controller watches free seats, buyers inside and payment errors. Payments slow? Admit fewer. Nothing free or held? Close the queue and say so.
- **Seat map.** 60,000 seats × 2 bits = 15 KB. 30,000 buyers asking every 2 s are 15,000 requests/s and 1.8 Gbit/s, all from the CDN. Age: 1 s to build + 1 s cache + 2 s until the next request = 4 s.

**7. Deep dive: late payments**

1. The customer pays for hold H. One transaction creates the order (`PAYING`) and extends the hold to at least 3 more minutes, once.
2. We ask the provider to **authorise**, with the order ID as idempotency key.
3. No answer? That is *unknown*, not *failed*. Repeat with the same key. A webhook (a call from the provider to us) and a job that asks for open payments give the final answer.
4. Authorised: one transaction changes the seats from `held` to `sold` and the order to `CONFIRMED`.
5. Only now **capture** the money, and repeat until it succeeds.

What can go wrong:

- Step 4 runs only `WHERE hold_id = :h AND status = 'held'`. If fewer rows change than expected, the hold was lost: **cancel the authorisation**. No money moved, so no refund is needed.
- After the 3 extra minutes, free the seats and cancel. A late "authorised" then finds no hold and is cancelled as well.
- Not every method can be split: [Stripe names ACH and iDEAL](https://docs.stripe.com/payments/place-a-hold-on-a-payment-method). There, a late success needs a refund, or you switch the method off for big sales.

**8. Failure modes**

| What breaks | Customers see | Reaction |
|---|---|---|
| Payment provider down | "Payment is delayed, your seats are safe" | stop admitting, extend holds once |
| Booking database fails over | up to a minute of errors | synchronous standby, so no confirmed sale is lost |
| Map builder down | an old map, more `409` | correctness is not affected |
| Gate passed by bots | seats held and never paid | limit holds per account; watch the share of unpaid holds |

**9. Trade-offs**

- A Redis hold is cheaper than a database hold but creates a second truth. Switch if one event needs many thousand holds per second.
- A random order is fair but frustrates people who came early. First come, first served rewards fast connections.
- Long holds are friendly but block seats. Measure how long buyers really need.
</details>

## Follow-up questions

**1. A festival sells 80,000 standing places without seat numbers. What changes?**

<details><summary>Answer</summary>

The seat rows become one counter: `UPDATE … SET available = available - 2 WHERE event_id = :e AND available >= 2`. Now every buyer updates the *same* row, so they line up. If a transaction keeps the row for 2 ms, the limit is about 500 per second. That is enough for 300 holds/s. For more, split the stock into 10 counters of 8,000. Expired holds must be added back, so here the sweeper matters.
</details>

**2. Ten sales start at 10:00. Does the design still work?**

<details><summary>Answer</summary>

Each event has its own queue, but the 50 payments per second are shared. At 5 per second each, every sale takes 80 minutes instead of 8. Better: different start times, or a second provider. No code removes this limit.
</details>

**3. How do you test this before the day?**

<details><summary>Answer</summary>

Load test a copy of production: 33,000 arrivals per second at the edge, 100 per second inside, and a fake provider that is slow, silent or late. After each run, check the rules: no seat in two confirmed orders, every captured payment has sold seats, no account has more than 4 tickets. Then switch off one component per run.
</details>

## More practice

- [Ticketmaster — The Eras Tour onsale explained (2022)](https://business.ticketmaster.com/press-release/taylor-swift-the-eras-tour-onsale-explained/) — 1.5 million invited fans and 3.5 billion requests: what a crowd looks like in reality, in the company's own words.
- [Cloudflare — How Waiting Room makes queueing decisions](https://blog.cloudflare.com/how-waiting-room-queues) — counting active users across many data centres without a central counter.
- [SeatGeek on the AWS architecture blog — Build a virtual waiting room (2021)](https://aws.amazon.com/blogs/architecture/build-a-virtual-waiting-room-with-amazon-dynamodb-and-aws-lambda-at-seatgeek) — another design, with a gate at the edge and a token service.
- [Stripe — Place a hold on a payment method](https://docs.stripe.com/payments/place-a-hold-on-a-payment-method) — authorise and capture in a real API.
- [Case study 18 — Online shop and flash sales](../02-case-studies/18_online_shop_and_flash_sales.md) — the same hold and the same waiting room for goods, solved in full (sections 6.3, 6.4 and 6.7).
