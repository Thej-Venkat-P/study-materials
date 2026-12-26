# DP-08 · Food delivery

**Combines:** lessons [01 — estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [07 — partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [08 — consistency and sagas](../01-fundamentals/08_consistency_cap_and_consensus.md), [09 — queues and the outbox](../01-fundamentals/09_message_queues_and_streaming.md) and [10 — API design](../01-fundamentals/10_api_design.md) · Full design problem · Difficulty: medium · ~60 min · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** Design the system behind a food delivery app. **Customers** order meals, **restaurants** cook them, **couriers** bring them. All three look at the same order at the same time, each on their own device, and each of them may do something unexpected.

- **2 million orders per day** in 100 cities. Half of them arrive in the 3 hours around dinner. The largest city has 10 % of all orders.
- At dinner **200,000 couriers** are online. Their phones send a position every 5 seconds.
- An order takes 40 minutes from payment to the door. A courier is busy with it for about 25 of them.

Targets:
- **No order is forgotten.** If nobody acts, the system does.
- **Matching:** a courier is found within 1 minute after the search starts, and is never booked twice.
- **Live map:** the courier's position is at most 10 seconds old.
- **Arrival time:** 80 % of the orders arrive inside the time window shown at checkout.
- **Failure in one city** must not stop the others.

Use two parts as black boxes: a **geospatial index** that answers "which couriers are near this point?" ([case study 10 — ride sharing and geospatial](../02-case-studies/10_ride_sharing_and_geospatial.md)) and a payment provider that can reserve and later collect money ([DP-05](DP-05_ticket_booking_ticketmaster.md)). Restaurant search and reviews are out of scope.

**Deliver** (the minutes are a suggestion):
- requirements per user group, and estimates (10 min);
- API per user group and the data model (10 min);
- one diagram (7 min);
- deep dives: (a) the order's states, with time limits and cancellations, (b) matching couriers, (c) live location and arrival time (25 min);
- failure modes and trade-offs (8 min).

## Rubric

**Basics**

- [ ] Computes the dinner peak from the prompt (about 93 orders/s, 4.6 × the average) instead of using 3 × average.
- [ ] Checks the number of couriers: 93/s × 25 min ≈ 139,000 busy at the same time, so 200,000 are enough but not generous.
- [ ] Lists what each of the three groups sees and may do.
- [ ] Treats positions (40,000/s, replaceable) and orders (few, precious) as different data with different stores.

**Solid**

- [ ] Writes down the states *and* who may cause each change, and rejects impossible changes.
- [ ] Changes a state in one atomic step, together with a history row and an event for the others.
- [ ] Gives every waiting state a time limit that survives a restart, with an action when it ends.
- [ ] Claims a courier atomically, and handles "declined" and "no answer".
- [ ] Shows a time *window*, and updates it when the kitchen or the courier is late.

**Strong**

- [ ] Sees that kitchen and courier work in parallel, and uses two state machines that meet at the handover.
- [ ] Starts the search at the right moment, and compares "nearest courier at once" with matching in small batches.
- [ ] Says what happens when demand is larger than the number of couriers, and what each group sees when a part fails.

## Hints

<details><summary>Hint 1 — a nudge</summary>

Write the life of an order as a list of events. Next to each event write who causes it, and what happens if that person does nothing for ten minutes.
</details>

<details><summary>Hint 2 — the states</summary>

The food is ready, but no courier has been found. Or: the courier is waiting, but the food isn't ready. Can one single status field say both things without a long list of combinations?
</details>

<details><summary>Hint 3 — when to search</summary>

The kitchen needs 15 minutes, and the next courier is 5 minutes away. What does it cost to send the courier now? What does it cost to wait too long?
</details>

<details><summary>Hint 4 — the key idea for matching</summary>

Two orders, two couriers. Order A: courier 1 needs 2 minutes, courier 2 needs 3. Order B: courier 1 needs 3 minutes, courier 2 needs 10. Serve A first with the nearest courier, then B. Is that the best total?
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s)

| Question | Calculation | Result |
|---|---|---|
| Orders, average | 2 M ÷ 10⁵ s | 20/s |
| Orders at dinner | 1 M ÷ 10,800 s | 93/s |
| Open orders at dinner | 93 × 2,400 s | 222,000 |
| State changes | 93 × about 12 per order | 1,100/s |
| Positions | 200,000 ÷ 5 s, 100 bytes each | 40,000/s, 4 MB/s |
| Latest positions in memory | 200,000 × 100 bytes | 20 MB |
| Live map updates | half of the open orders are on the way, ÷ 5 s | 22,000 messages/s |
| Orders stored | 2 M × 5 KB | 10 GB per day, 3.7 TB per year |

*What the numbers decide:* one relational node could take 1,100 changes/s. We still split by **city**, to contain failures: an order never leaves its city. Positions would be too many for that database, and nobody needs the old ones. The hard part is **coordination**.

**2. API**

| Who | Calls |
|---|---|
| Customer | `POST /orders` (with `Idempotency-Key`), `GET /orders/{id}`, `POST /orders/{id}/cancel`, a WebSocket for status and map |
| Restaurant | a stream of new orders, `POST /orders/{id}/accept {prep_minutes}`, `/reject`, `/ready` |
| Courier | `POST /me/locations` (small batches), `POST /offers/{id}/accept`, `POST /deliveries/{id}/events {event_id, type, at}` |

A courier in a cellar has no network. So the app stores events and sends them later, with their own time and an `event_id` that makes repeating safe.

**3. Data model**

Relational, one partition per city:
- `orders(order_id, city_id, customer_id, restaurant_id, status, version, amount, promised_from, promised_to)`
- `deliveries(delivery_id, order_id, courier_id, status, offer_expires_at)`
- `couriers(courier_id, city_id, status, delivery_id)`
- `events(event_id UNIQUE, order_id, type, actor, at)` — the history, for support and disputes
- `timers(due_at, order_id, expected_status, action)`

In memory: the latest position per courier (expires after 30 s) and the geospatial index.

**4. High-level design**

```mermaid
flowchart TD
    C["Customer app"] --> GW["Gateway"]
    R["Restaurant tablet"] --> GW
    K["Courier app"] --> GW
    GW --> OS["Order service<br/>state machines"]
    OS --> DB[("City database<br/>orders, couriers, timers")]
    GW -->|"positions, 40,000/s"| LS["Location service"]
    LS --> GI[("Positions in memory<br/>geospatial index")]
    DB -->|"outbox"| E["Event log"]
    E --> M["Matcher<br/>one per zone"]
    GI --> M
    M -->|"offer"| OS
    E --> T["Arrival time service"]
    GI --> T
    E --> N["Push service<br/>three audiences"]
    T --> N
```

*Reading the diagram:* only the order service changes states. All other parts listen to events and send requests.

**5. Deep dive: the states**

Kitchen and courier work at the same time. One status field would need combinations such as "ready, no courier". So use two machines:

- **Order:** `CREATED → PAID → ACCEPTED → READY → HANDED_OVER → COMPLETED`
- **Delivery:** `WAITING → SEARCHING → OFFERED → ASSIGNED → AT_RESTAURANT → PICKED_UP → DELIVERED`

They meet twice: `PICKED_UP` moves the order to `HANDED_OVER`, and `DELIVERED` moves it to `COMPLETED`. `CANCELLED` can follow most states. `PAID` means that the money is reserved; we collect it at the handover.

One change is one transaction: update the state, write the history row, write the outbox event, set the next timer.

```sql
UPDATE orders SET status = 'ACCEPTED', version = version + 1
WHERE order_id = :id AND status = 'PAID';
```

Zero changed rows means "too late" or "repeated": return the current state, do nothing. If the customer cancels in the second in which the restaurant accepts, exactly one of them wins.

**Time limits** are rows in `timers`, not timers in the memory of a server. A worker reads the due rows; `expected_status` makes an outdated timer harmless.

| Waiting in | Limit | Then |
|---|---|---|
| `PAID` | 3 min | ring the tablet again; after 5 min cancel and release the money |
| `OFFERED` | 30 s | offer to the next courier |
| `SEARCHING` | 5 min | higher pay, larger radius; later inform the customer |
| `ASSIGNED`, courier doesn't move | 5 min | ask; then release and search again |
| `ACCEPTED`, past the promised time | 10 min | new arrival time, inform customer and courier |

**Cancelling** depends on the state. Before `ACCEPTED`: free. After it: the restaurant is paid for the food. After `HANDED_OVER`: only support can do it. Each cancellation is a **saga** (a chain of steps, each with an undo action): release the courier, stop the kitchen, return the money.

**6. Deep dive: matching**

**When?** At once is wrong: with 15 minutes of cooking and a courier 5 minutes away, the courier would wait 10 minutes, and couriers are scarce. Start at *expected ready time − travel time − 3 minutes reserve*.

**How?**

| Option | Good | Problem |
|---|---|---|
| Nearest free courier, order by order | simple, instant | the first order takes a courier that another one needs more |
| Offer to all nearby | fast | a race; nine of ten get "too late" |
| **Small batches** | best total | adds up to 30 s, plus 30 s for the answer |

In hint 4, "nearest first" gives 2 + 10 = 12 minutes. The other pairing gives 3 + 3 = **6 minutes**. So the matcher collects the orders of a zone for 30 s and minimises the total cost: travel time, waiting time, lateness. This is the *assignment problem*, and standard solvers exist.

Size: the largest city has 9.3 orders/s, about 280 per round. With the 20 nearest couriers each, that is 5,600 pairs: small enough to solve within a second, if travel times are estimated and not computed by a full route planner. Two orders from one restaurant in the same direction can go to one courier, if neither gets more than 6 minutes later. The paper [Batching and Matching for Food Delivery in Dynamic Road Networks](https://arxiv.org/abs/2008.12905) (2020) studies both steps with data from real cities.

**Never twice.** Zones overlap at their borders, and an old matcher may still run after a failover. So the matcher only *proposes*. The database decides: `UPDATE couriers SET status = 'OFFERED' … WHERE courier_id = :c AND status = 'FREE'`. Zero rows: take the next candidate.

**7. Deep dive: live location and arrival time**

- **Positions** overwrite each other in memory. A sampled track per delivery goes to object storage for disputes, for 30 days.
- **Map:** only customers of *this* delivery receive the position, only from pickup to door. This protects the courier and saves messages. The app moves the symbol smoothly between two updates.
- **Arrival time** = the rest of the cooking + the way to the restaurant + handover + the way to the door. The kitchen is the least certain part: learn it per restaurant, hour and order size, and correct it with the number of open orders. For the way, take a route planner and learn its typical error, as Uber does in [DeeprETA](https://arxiv.org/abs/2206.02127) (2022).
- Show a window ("18:40–18:55"). Recompute after each state change and every 30 s (7,400/s at dinner), but change the display only if it moves by more than 2 minutes.
- **Measure** the share of orders inside the *first* window.

**8. Failure modes**

| What breaks | Who sees what | Reaction |
|---|---|---|
| Restaurant tablet offline | customer: "waiting for the restaurant" | missing heartbeat (regular sign of life) → automatic call; hide the restaurant from new customers |
| Courier's phone dies after pickup | the map stands still | show the last time; call; after a limit, support sends a new meal |
| Matcher of a zone dies | the search takes longer | another instance takes over; open orders are in the database |
| Positions are lost | no map; estimates get worse | phones refill the memory within 5 s |
| City database fails over | this city pauses up to a minute | the apps repeat with the same IDs |
| Rain: too many orders | longer times, higher fee | smaller delivery radius, pause new orders before promises break |

**9. Trade-offs**

- Batches of 30 s against instant offers: at night, with few orders, use the nearest courier.
- Two state machines need rules where they meet, but avoid dozens of combined states.
</details>

## Follow-up questions

**1. A courier taps "delivered", but the customer says nothing arrived. What does your design offer support?**

<details><summary>Answer</summary>

The history rows with actor and time, the stored track of the courier, and proof from the handover: a photo or a short code that the customer tells the courier. Support decides, and the refund is a new event.
</details>

**2. The restaurant accepts, and two minutes later one dish is sold out. How do you model it?**

<details><summary>Answer</summary>

Not as a new order status. It is a change request with its own small life: proposed, accepted, refused or expired. The kitchen proposes a replacement, and the customer has 3 minutes. Then the dish is removed and the amount lowered. This is easy, because the money was only reserved and we collect less.
</details>

**3. Groceries come next: 60 items per order, picked by a person in a shop. What stays, what changes?**

<details><summary>Answer</summary>

Payment, delivery, matching and the map stay. The kitchen's machine is replaced by a picking machine (per item: found, replaced, missing). Stock matters now, and the final price is known only at the end. That the delivery machine does not change shows that the split was right.
</details>

## More practice

- [InfoQ — DoorDash redesigns its dispatch platform (2026)](https://www.infoq.com/news/2026/11/doordash-dispatch-redesign) — one part keeps the state of each dispatch, other parts only calculate.
- [Batching and Matching for Food Delivery in Dynamic Road Networks (2020)](https://arxiv.org/abs/2008.12905) — when one courier should carry two orders, and how to choose.
- [DeeprETA: An ETA Post-processing System at Scale (Uber, 2022)](https://arxiv.org/abs/2206.02127) — a route planner corrected by a learned model.
