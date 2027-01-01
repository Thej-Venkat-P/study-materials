# Online shop and flash sales: Amazon — sell every unit once, also when a million people want it

**10 · System design › Case studies · Lesson 18** · ~120 min · Level: Core · Prerequisites: [payment system](11_payment_system.md), [transactions and concurrency](../../02-core-cs/01-databases/11_transactions_and_concurrency.md), [queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md), [microservices and sagas](../01-fundamentals/18_microservices_and_architecture_patterns.md) · updated: 2027-01-02

## What you'll learn

- Split a shop into parts that may be a little wrong (catalogue, search, cart) and parts that must be exact (stock, orders, money).
- Build a **cart** that accepts every change, works without login, and can be merged.
- See how two parallel requests sell one unit twice, and repair it with one conditional statement.
- Reserve stock with an end time, so that exactly one of "paid" and "expired" wins.
- Recognise a **hot row**, calculate its limit, and choose between buckets, one row per unit, and grouped writes.
- Run the checkout as a **saga**, and say for every step what happens when it fails.
- Design a **flash sale**: 1 million people, 1,000 units, and a fair answer for everybody.

## Big picture

> **Try it first.** Take 45 minutes and a blank page: "Design an online shop like Amazon. On Friday at 12:00 we sell 1,000 game consoles at a special price, and 1 million people will come." Then read on and compare.

Think of a large department store. In the halls, thousands of people look at things, and the labels on the shelves may be a few minutes old. Nobody minds. At the cash desk everything is exact: this article, this price, this customer. And in the stockroom somebody keeps a list: what is there, and what has been put aside for whom?

An online shop has the same three rooms, and they need different designs:

| Room | Requests | May it be slightly wrong? | What it needs |
|---|---|---|---|
| Halls: catalogue, search, pictures | very many, only reading | yes, some minutes old is fine | caches and a CDN |
| Trolley: the cart | many small writes | a strange cart can be corrected by the customer | never refuse a change |
| Cash desk and stockroom: orders, stock | few | **no** | transactions, reservations, one source of truth |

What makes this system special is the **stock**. A photo can be shown to a million people. A console can be sold to one. And the harder a product is wanted, the more people change the *same* number at the same moment. Nearly all difficult parts of this lesson come from that.

**About real companies.** Amazon doesn't publish how its shop handles stock today. What we do know comes from single documents, and we use them where they fit: the Dynamo paper of 2007 about the cart, and Shopify's article of May 2026 about reservations. Everything else here is our own design.

Related lessons: the payment itself is [case 11](11_payment_system.md). Numbered seats and a waiting room for 2 million fans are [DP-05](../03-assignments/DP-05_ticket_booking_ticketmaster.md); do that one as a timed exercise after this lesson.

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| How large is the shop? | 50 million visitors per day, 5 million orders per day, 100 million products |
| Do we own the goods, or do other sellers? | our own goods in several warehouses. Sellers come in exercise 5 |
| May we sell something that we don't have? | no, not knowingly. A unit that gets lost in the warehouse is an exception with an apology |
| When does a customer get a promise? | when the order is confirmed. Not when something lies in the cart |
| When do we take the money? | when the parcel leaves. Before that we only reserve it on the card |
| How often are there flash sales? | once a week, known days in advance |

**Functional requirements**

1. Search and browse; a product page shows price and availability.
2. Put things into a cart, without an account too. After the login the cart is complete.
3. Order: reserve the stock, authorise the payment, confirm.
4. Follow the order, cancel it, return goods.
5. Flash sale: a limited number of units, one per customer, from a fixed moment.

**Non-functional requirements**

- **Correct stock:** confirmed orders never exceed the units that we have.
- **No lost orders:** a confirmed order survives the failure of any server.
- **Cart:** 99.99 % available. It is better to show an old cart than none.
- **Product page:** under 300 ms at p95. Price at most 1 minute old, availability at most 10 s.
- **Order:** a clear answer within 5 s for 99 %.
- **Isolation:** a flash sale must not slow down the rest of the shop.

**Out of scope:** recommendations ([case 13](13_ml_system_recommendations.md)), reviews, routes inside the warehouse, tax, fraud scoring.

## 2. Estimates

One day ≈ 10⁵ s, peak = 3 × average, decimal units. A "sale day" such as Black Friday has 10 × the average.

| Quantity | Calculation | Result |
|---|---|---|
| Page views | 50 M × 20 ÷ 10⁵ | 10,000/s, **30,000/s at peak** |
| Cart changes | 50 M × 2 ÷ 10⁵ | 1,000/s, 3,000/s at peak, 10,000/s on a sale day |
| Orders | 5 M ÷ 10⁵ | 50/s, **150/s at peak**, 500/s on a sale day |
| Order lines, 3 per order | | 150/s, 450/s at peak, 1,500/s on a sale day |
| Changes of stock and reservations | 3 per line: reserve, confirm, ship | 1,350/s at peak, **4,500/s on a sale day** |
| Product data | 100 M × 10 KB | 1 TB |
| Pictures | 100 M × 5 × 300 KB | 150 TB |
| Stock rows | 100 M × 3 warehouses × 100 bytes | 30 GB |
| Carts | 200 M × 2 KB | 400 GB |
| Orders | 5 M × 5 KB | 25 GB per day, 9 TB per year |

The flash sale, separately:

| Quantity | Calculation | Result |
|---|---|---|
| People without a console | 999,000 of 1 M | **99.9 %** |
| The page for everybody within one minute | 1 M × 500 KB × 8 ÷ 60 s | 67 Gbit/s |
| Clicks in the first second, if half of them click at once | | **500,000/s** |
| The same load on app servers (1,000 requests/s each) | | 500 servers, for one second |
| Orders that can exist at all | | 1,000 |

**What the numbers decide**

- **200 page views come before one order.** Reading and ordering are two systems that share only a few facts.
- **Orders are few.** 500 per second on the worst day. We can afford careful transactions.
- **Stock rows are tiny but restless.** 30 GB fit on one machine, yet 4,500 changes per second are above the few thousand that one relational node takes. So we partition by product.
- **In a flash sale the ordering is not the problem.** 1,000 orders are nothing. The problem is to tell 999,000 people "no" cheaply, politely and fairly.

## 3. API

```text
GET    /v1/products/{sku}          → { title, images, price, availability: "in_stock" | "few" | "none" }
GET    /v1/search?q=…&cursor=…

GET    /v1/cart
PUT    /v1/cart/items/{sku}        { quantity: 2 }              0 removes the line
POST   /v1/checkouts               → 201 { checkout_id, lines, total, valid_until }
POST   /v1/orders                  Idempotency-Key: 7c1e…       { checkout_id, payment_token }
                                   → 202 { order_id, state: "pending" }
GET    /v1/orders/{id}             → { state, lines, parcels }
POST   /v1/orders/{id}/cancel
POST   /v1/orders/{id}/returns     { lines: [ … ], reason }

POST   /v1/sales/{id}/entry        → 201 { entry_id }           before the sale
GET    cdn/sales/{id}/state.json   → { phase, places_called, units_left }
```

**SKU** means *stock keeping unit*: the number of one exact variant, for example "T-shirt, blue, size M". Stock is always counted per SKU, never per product page.

Three details:

- **The cart uses `PUT` with the final quantity,** not "add one more". Repeating it after a timeout changes nothing ([lesson 10](../01-fundamentals/10_api_design.md)).
- **A checkout is a frozen offer.** It contains prices, shipping costs and the total, and it is valid for 15 minutes. The order refers to it. So nobody can send us a price, and the price can't change between looking and clicking.
- **The order answers `202`:** "I have your order and I'm working on it." The result comes one or two seconds later, by asking again or by a push.

## 4. Data model

| Data | Key | Content | Store |
|---|---|---|---|
| `products` | `sku` | title, text, attributes, pictures | document or relational store, copied into the search index |
| `prices` | `sku`, `valid_from` | amount in the smallest unit, currency | relational; the current price is cached for a minute |
| `cart_items` | `cart_id`, `sku` | quantity, time of the change, price when it was added | partitioned key–value store |
| `stock` | `sku`, `warehouse`, `bucket` | `on_hand`, `reserved` | relational, partitioned by `sku` |
| `reservations` | `order_id`, `sku`, … | quantity, state, `expires_at` | same partition as its `stock` row |
| `orders`, `order_lines` | `order_id` | state, address, **copy** of title and price | relational, partitioned by `order_id` |
| `parcels` | `parcel_id` | order, warehouse, lines, state | relational, with the orders |
| `outbox` | | events for other services | next to orders and stock |

**Two numbers instead of one.** The heart of the stock table:

```text
on_hand    what physically lies in the warehouse             changes: delivery, shipment, counting
reserved   what has been promised to open orders             changes: order, cancellation, expiry, shipment
available  = on_hand − reserved                              calculated, never stored
```

Follow one unit: a delivery of 10 arrives (`10 / 0`). Ana orders one (`10 / 1`, so 9 are available). Her parcel leaves (`9 / 0`, still 9 available). With a single number you couldn't say on the evening of a sale whether a difference in the shelf is a theft or an open order.

**Why a relational store for stock and orders?** A reservation changes two rows together: the number and the record of who has it. That is a small transaction. And `CHECK (reserved BETWEEN 0 AND on_hand)` is a last wall: even a wrong program can't oversell. For the cart we choose differently, see 6.1.

## 5. High-level design

**Browsing: fast, cached, slightly old**

```mermaid
flowchart TD
    B["Browser, app"] -->|"pictures, scripts"| CDN["CDN"]
    B -->|"pages, search"| W["Shop servers"]
    W -->|"text: 10 min,<br/>price: 1 min,<br/>availability: 10 s"| C[("Cache")]
    C -. "miss" .-> P[("Products<br/>and prices")]
    W --> S["Search<br/>index"]
    W -->|"every change accepted"| K[("Carts")]
    P -->|"change events"| S
    ST[("Stock")] -->|"few / none / in stock"| C
```

The product page is put together from parts of different age. Title and text change rarely, so they stay in the cache for ten minutes. The price for one minute. The availability for ten seconds, and only as a word ("in stock", "few", "none"). It's a **hint**. The real check comes with the order. The search index gets changes through events and is some seconds behind ([lesson 17](../01-fundamentals/17_search_systems.md)). When a product sells out, search may still show it for a moment. That costs one disappointed click, not a wrong order.

**Ordering: slow enough to be right**

```mermaid
flowchart TD
    B["Browser, app"] -->|"1 · order"| O["Order service<br/>leads the saga"]
    O -->|"2 · pending<br/>5 · confirmed"| OD[("Orders,<br/>parcels, outbox")]
    O -->|"3 · reserve"| I["Stock service"]
    I --> ST[("Stock, reservations<br/>partitioned by SKU")]
    O -->|"4 · authorise"| PAY["Payment service<br/>case 11"]
    OD -->|"events"| Q["Event log"]
    Q --> WH["Warehouse"]
    Q --> M["E-mail, push"]
    WH -->|"6 · parcel left:<br/>take the money"| O
```

1. The browser sends the checkout number, a payment token and an idempotency key.
2. The order is stored as `pending`, with a copy of all prices. From here on, a crash can't lose it.
3. All units are reserved. If one is missing, the customer hears it now and no money has moved.
4. The payment service reserves the amount on the card.
5. The order becomes `confirmed`. This is the promise. The warehouse and the mail service learn it from an event.
6. When a parcel leaves the warehouse, its share of the money is taken.

Amazon's terms describe the same order of things: "We generally do not charge your credit card until after your order has entered the shipping process" ([Conditions of Use](https://www.amazon.com/gp/help/customer/display.html?nodeId=508088), read in January 2027).

## 6. Deep dives

### 6.1 The cart that never says no

A cart is a wish list with quantities. It isn't a promise, and nobody is hurt if it is a little wrong, because the customer checks it before paying. But a cart that refuses "add" costs a sale. So its rule is: **accept every change, and repair later.**

**The famous example.** Amazon's paper about the key–value store [Dynamo (2007)](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf) uses the cart as its main case: an "Add to Cart" may never be forgotten or rejected, even if the newest state can't be reached. Then the change is made on an older copy, and the two versions are merged later. The paper is honest about the price: added things are never lost, but **deleted things can come back.**

Let us watch this happen. Lena's cart contains a lamp and a book. A network fault separates two replicas.

| Step | Replica A (phone) | Replica B (laptop) |
|---|---|---|
| Start | lamp, book | lamp, book |
| Lena removes the book on the phone | lamp | lamp, book |
| Lena adds a mug on the laptop | lamp | lamp, book, mug |
| The fault ends: merge by *union* | lamp, **book**, mug | lamp, **book**, mug |

The union can't know whether the phone *removed* the book or has *never seen* it. Both look the same: no book.

**The repair: remember the deletion.** Store each line separately, with the time of its last change, and don't delete a line. Set its quantity to 0 instead. Such a record of a deletion is called a **tombstone**.

| Line | Replica A | Replica B | Merge: the newer change wins, per line |
|---|---|---|---|
| lamp | 1, 10:00 | 1, 10:00 | 1 |
| book | **0, 10:07** | 1, 10:01 | **0**, so it stays removed |
| mug | never seen | 1, 10:08 | 1 |

**What just happened:** "0 since 10:07" is a fact that can win against "1 since 10:01". A missing line is no fact at all. Tombstones are removed after 30 days, when all copies surely know them.

What remains? Two devices that change the *same* line within the same second. One of them loses, and the customer sees it in the cart. For a cart that's fine. For stock it would not be.

How often do carts diverge? In the 24 hours that the paper measured, [99.94 % of the requests](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf) saw exactly one version. So merging is a rare path. Test it on purpose, because normal use won't.

*Our decision:* a partitioned key–value store, one entry per `(cart_id, sku)`, newest change per line wins. [Case 03](03_distributed_key_value_store_and_cache.md) builds such a store and compares it with the vector clocks of the paper.

**Before the login.** A visitor without an account gets a random `cart_id` in a cookie. After the login there are two carts: the anonymous one and the one of the account.

- *Which quantity, if both contain the lamp?* Take the **larger** number, not the sum. Most people put the same thing in twice because they couldn't see it the first time. There's a second reason: if the login runs twice (two tabs), a sum would count twice, the larger number doesn't change.
- *What then?* Mark the anonymous cart as `merged_into: account cart`, so that an old tab finds the new one.
- *After the logout* show an empty cart. The computer may belong to a library.

**What is not in the cart:** the true price. We store the price at the time of adding only to say "the price has changed since you added it". And no stock. If carts reserved goods, one person could empty the shop by clicking.

### 6.2 Two requests, one console

There is one console left. Ana and Ben click in the same moment. The simple program reads the number, checks it, and writes the new one:

```mermaid
sequenceDiagram
    participant A as Ana's request
    participant S as Stock row
    participant B as Ben's request
    Note over S: available = 1
    A->>S: SELECT available
    S-->>A: 1
    B->>S: SELECT available
    S-->>B: 1
    Note over A,B: both programs decide: 1 is enough
    A->>S: UPDATE available = 0
    B->>S: UPDATE available = 0
    Note over S: available = 0, and two orders exist
```

*Reading the diagram:* the mistake isn't in one line. It is the gap between reading and writing. In this gap, the other request can read the same number.

How likely is it? Each buyer has two steps, so there are six possible orders. We try them all:

```python
from itertools import permutations


def run(order, stock=1):
    """Each buyer appears twice: first the read, then the write."""
    has_read, sold = {}, 0
    for buyer in order:
        if buyer not in has_read:
            has_read[buyer] = stock              # SELECT stock
        elif has_read[buyer] >= 1:
            stock = has_read[buyer] - 1          # UPDATE stock = (what I read) - 1
            sold += 1
    return sold, stock


for order in sorted(set(permutations("AABB"))):
    sold, stock = run(order)
    print(" ".join(order), "| sold:", sold, "| stock in the table:", stock, "| oversold" if sold > 1 else "")
```

```text
A A B B | sold: 1 | stock in the table: 0 
A B A B | sold: 2 | stock in the table: 0 | oversold
A B B A | sold: 2 | stock in the table: 0 | oversold
B A A B | sold: 2 | stock in the table: 0 | oversold
B A B A | sold: 2 | stock in the table: 0 | oversold
B B A A | sold: 1 | stock in the table: 0 
```

**What just happened:** four of six orders sell the console twice. Only when one request finishes completely before the other starts, the result is right. And look at the last number: the table says 0 in *every* case. There is no negative stock and no error message. You learn about the oversell days later, from the warehouse.

A transaction around the two statements doesn't help by itself. At the usual isolation level `READ COMMITTED`, both transactions may still read 1.

**The repair: check and change in one statement.**

```sql
UPDATE stock
SET    reserved = reserved + 1
WHERE  sku = 'console' AND warehouse = 'W1'
  AND  on_hand - reserved >= 1;          -- 1 row changed: you have it. 0 rows: sold out
```

Now follow the same moment again. Ana's statement locks the row and changes it. Ben's statement finds the row locked and **waits**. When Ana commits, the database gives Ben the *new* row and [checks his `WHERE` again](https://www.postgresql.org/docs/current/transaction-iso.html). `on_hand − reserved` is now 0, so the condition is false, and "0 rows changed" tells our program: sold out. (That is how PostgreSQL describes it for `READ COMMITTED`.)

| Other ways | How | Why not our first choice |
|---|---|---|
| `SELECT … FOR UPDATE`, then `UPDATE` | lock first, then read | correct, but two round trips, and the lock is held longer |
| version number | write only if the version is still the one I read | correct, but on a wanted product most attempts fail and must repeat |
| lock in Redis, then the database | one buyer at a time | a second system that can fail between the two steps |
| counter in Redis (`DECR`) | very fast | two truths, see 6.4 |

### 6.3 Reservations that end

When do we take a unit out of the available stock? There are four moments:

| Moment | Advantage | Problem |
|---|---|---|
| put into the cart | the customer feels safe | most carts are never bought. One person blocks units for days |
| checkout page opened | no bad surprise after typing the card number | many people leave here too. Robots can block everything |
| **"Buy now" clicked** | the hold lasts only as long as the payment | sometimes "sorry, just sold out" after the click |
| after the payment | nothing is ever blocked for nothing | people pay and get nothing |

*Decision:* at "Buy now" for normal products. The hold lasts **10 minutes**, because the bank may ask the customer to confirm the payment in an app. Shopify does the same, with a hold of ["several minutes"](https://shopify.engineering/scaling-inventory-reservations) during the payment (2026).

Here is the complete mechanism as a small program. It uses SQLite, so you can run it. Two rules matter more than the syntax: **first the reservation, then the stock**, and **whoever changes the state returns the units**.

```python
import sqlite3

db = sqlite3.connect(":memory:", isolation_level=None)
db.executescript("""
CREATE TABLE stock (sku TEXT PRIMARY KEY, on_hand INT, reserved INT,
                    CHECK (reserved BETWEEN 0 AND on_hand));
CREATE TABLE reservations (order_id TEXT, sku TEXT, quantity INT, state TEXT, expires_at INT,
                           PRIMARY KEY (order_id, sku));
INSERT INTO stock VALUES ('console', 3, 0);
""")


def reserve(order_id, sku, quantity, now):
    db.execute("BEGIN IMMEDIATE")
    new = db.execute("INSERT INTO reservations VALUES (?, ?, ?, 'held', ?) "
                     "ON CONFLICT DO UPDATE SET state = 'held', expires_at = excluded.expires_at "
                     "WHERE state = 'expired'",  # an ended reservation may be made again
                     (order_id, sku, quantity, now + 600)).rowcount
    if not new:                                  # the same request again, and the units are still ours
        db.execute("COMMIT")
        return "already reserved"
    ok = db.execute("UPDATE stock SET reserved = reserved + ? WHERE sku = ? AND on_hand - reserved >= ?",
                    (quantity, sku, quantity)).rowcount
    db.execute("COMMIT" if ok else "ROLLBACK")   # the rollback also removes the reservation
    return "reserved" if ok else "sold out"


def give_back(now):
    """The sweeper: ends reservations that are too old."""
    for order_id, sku, quantity in db.execute("SELECT order_id, sku, quantity FROM reservations "
                                              "WHERE state = 'held' AND expires_at < ?", (now,)).fetchall():
        db.execute("BEGIN IMMEDIATE")
        mine = db.execute("UPDATE reservations SET state = 'expired' "
                          "WHERE order_id = ? AND sku = ? AND state = 'held'", (order_id, sku)).rowcount
        if mine:                                 # only whoever changed the state returns the units
            db.execute("UPDATE stock SET reserved = reserved - ? WHERE sku = ?", (quantity, sku))
        db.execute("COMMIT")


for order_id, quantity in [("o1", 1), ("o2", 1), ("o2", 1), ("o3", 2), ("o4", 1)]:
    print(order_id, quantity, reserve(order_id, "console", quantity, now=0))
give_back(now=601)
give_back(now=602)                               # a second sweeper does no harm
print("after the sweeper:", db.execute("SELECT on_hand, reserved FROM stock").fetchone())
print("o1 once more:", reserve("o1", "console", 1, now=700), db.execute("SELECT on_hand, reserved FROM stock").fetchone())
```

```text
o1 1 reserved
o2 1 reserved
o2 1 already reserved
o3 2 sold out
o4 1 reserved
after the sweeper: (3, 0)
o1 once more: reserved (3, 1)
```

**What just happened:** order `o2` came twice, for example because its first answer got lost. The primary key `(order_id, sku)` noticed it, and no second unit was taken. `o3` wanted two units when only one was left, so nothing was reserved. It doesn't get a half order. Then the sweeper (a small job that runs every few seconds) ended all reservations. Running it twice didn't return units twice. The last line is easy to forget: `o1` comes back after its reservation has ended. Its row still exists, so a simple `ON CONFLICT DO NOTHING` would answer "already reserved", although the unit was given back. That's why an `expired` row is turned into `held` again, and a unit is taken again.

**Why first the reservation, then the stock?** The stock row is the one that everybody wants. Its lock is held until the commit. If it's the last thing we touch, we hold it for the shortest time. And because every program uses the same order, two of them can't block each other (a deadlock). If one order needs several SKUs in the same partition, sort them first.

**The payment arrives in the last second.** At 10:00 minutes the sweeper wants to end the reservation, and at the same moment the payment service says "authorised". Both do a conditional update on the *same row*:

```sql
UPDATE reservations SET state = 'confirmed' WHERE order_id = :o AND state = 'held';   -- order service
UPDATE reservations SET state = 'expired'   WHERE order_id = :o AND state = 'held';   -- sweeper
```

One of them changes the row, the other one changes nothing. There's no third case. If the order service loses, it tries to reserve again. Often there are still units. If not, it releases the amount on the card, and the customer reads: "Your payment took too long, and the item is gone. You haven't paid anything."

### 6.4 One row, many buyers

The conditional update is correct, and it has a speed limit. All buyers of one product wait for the same row lock. If one transaction needs 5 ms, then 1 ÷ 0.005 s = **200 reservations per second** get through. Such a row is called a **hot row**.

Is that bad? Calculate before you build anything:

| Sale | Needed | With one row (200/s) |
|---|---|---|
| normal product | a few per minute | nobody waits |
| 1,000 consoles | 1,000 | 5 seconds, then it's over. **One row is enough** |
| 50,000 T-shirts, 5,000 orders per second | 5,000/s | 250 seconds, and the line in front of the lock grows by 4,800 per second |

So the famous flash sale with few units *doesn't* have a hot-row problem, if you keep the other 999,000 people away from the row (6.7). The problem appears with **many units and many buyers**. Four ways to solve it:

**Way 1: buckets.** Split the 50,000 units into 25 rows of 2,000. Each order goes to the row `hash(order_id) mod 25`, so a repeated request meets the same row. 25 × 200 = 5,000 reservations per second.

The price appears at the end of the sale. Buckets don't empty at the same time. In a simulation (300 runs, random buckets), the first customer met an empty bucket when 4 % of the 50,000 units were left. With 1,000 units in 10 buckets it was 14 %. That customer must not read "sold out". So:

- an empty bucket means: try the next one, in a fixed order;
- a job moves units between buckets, and joins them into one row when less than 10 % are left;
- an order for three units needs a bucket that has three. Otherwise take them from several buckets in one transaction, sorted by number.

**Way 2: one row per unit.** Ten units are ten rows, and a reservation takes any free row: `SELECT … FOR UPDATE SKIP LOCKED LIMIT 1`. `SKIP LOCKED` says: if somebody is just taking this row, don't wait, take the next one. Shopify [described this design in May 2026](https://shopify.engineering/scaling-inventory-reservations). They keep at most 1,000 such rows per item and place, and fill them up from the inventory ledger when they run low.

**Way 3: group the requests.** Put them into a queue per product. One worker takes 50 at a time and runs *one* transaction: reserve up to 50 units, write 50 reservations. 200 transactions × 50 = 10,000 per second. Each customer waits some milliseconds more, and the worker has to be replaced when it dies.

**Way 4: count in memory.** Redis does about 100,000 simple operations per second per node, and `DECR` is atomic. But the reservation then lives in Redis and the order in the database. If a server dies between the two steps, a unit is gone, or sold twice after a failover. This isn't only theory: Shopify had its reservations in Redis and moved them to MySQL, because reservation and inventory can then change [in one transaction](https://shopify.engineering/scaling-inventory-reservations).

*Decision:* one row for everything, and buckets only for products that marketing announces. Memory is useful as a **filter** in front: "certainly sold out" can be answered from a cache. "You have it" comes only from the database.

### 6.5 Checkout as a saga

An order touches four systems: orders, stock (several partitions), the payment provider, the warehouse. No database transaction covers them all. [Lesson 18 of the fundamentals](../01-fundamentals/18_microservices_and_architecture_patterns.md) introduces the **saga**: a chain of local transactions, with a **compensation** for each step that may have to be taken back. Here is ours, with the payment declined:

```mermaid
sequenceDiagram
    participant B as Browser
    participant O as Order service
    participant S as Stock service
    participant P as Payment service
    B->>O: order (key K, checkout C)
    O->>O: save order 91 = pending, prices copied
    O-->>B: 202, order 91
    O->>S: reserve line 1, line 2 (order 91)
    S-->>O: both reserved for 10 minutes
    O->>P: authorise EUR 518 (key: order 91)
    P-->>O: declined
    O->>S: release order 91
    S-->>O: released
    O->>O: order 91 = failed, reason: card declined
    O-->>B: "Your card was declined. Your cart is unchanged."
```

*Reading the diagram:* the order service leads (**orchestration**), and it writes its state before every command. After a crash, it reads all orders in `pending` and continues. Each command carries the order number, so the receiver recognises a repetition.

For every step, know three answers:

| Step | If it says "no" | If there is no answer | Compensation |
|---|---|---|---|
| reserve stock | tell the customer which line is missing | ask again with the same order number | release |
| authorise payment | release the stock | **unknown, not failed**: ask again with the same key ([case 11, 6.3](11_payment_system.md)) | cancel the authorisation |
| confirm the order | can't say no: it's our own database | repeat | from here on only by a cancellation |
| hand over to the warehouse | "item not on the shelf" | the event is repeated until it is confirmed | other warehouse, or cancel the line and apologise |
| take the money | rare: authorisation expired | repeat with the same key | refund |

**Why this order of the steps?** First what is easy to take back (a reservation costs nothing), then the step that decides (the card), then what must succeed if it's repeated. If we took the card first, every "sold out" would need a refund.

**Several lines.** The lines of an order lie in different partitions. We reserve them one after the other, each in its own small transaction. If the third fails, the first two are released. Somebody else may see "sold out" for a second although the unit comes back. That's acceptable.

**Several warehouses.** The lamp is in W1, the book in W3. The order gets two **parcels**, each with its own state. The stock service chooses the warehouses: first one that has everything, otherwise the smallest number of parcels. The money is taken per parcel. Not every payment method allows several captures for one authorisation; [Stripe's documentation](https://docs.stripe.com/payments/place-a-hold-on-a-payment-method) says that most payments allow only one. Then take the total with the first parcel and refund what never ships.

**An authorisation ends too.** For online card payments it's [usually 7 days](https://docs.stripe.com/payments/place-a-hold-on-a-payment-method) (Stripe's table, as of January 2027). If a console is delivered in three weeks, authorise again shortly before it ships.

### 6.6 Prices, states, cancellations, returns

**The price belongs to the order.** The catalogue says €499 at 11:00 and €549 at 11:05. What does Ana pay? Exactly what her checkout page showed. So the price is copied twice: from the catalogue into the checkout (valid for 15 minutes) and from the checkout into the `order_lines`. Title, tax rate and discount are copied as well. An invoice from 2027 must look the same in 2034, even if the product doesn't exist any more.

What if the price was a typing error, €4.99 instead of €499? A limit in the price tool ("more than 50 % lower needs a second person") is cheaper than any repair. Amazon's terms allow it to [cancel such orders](https://www.amazon.com/gp/help/customer/display.html?nodeId=508088).

**The state machine belongs to the parcel,** because the parts of an order can travel separately:

```mermaid
stateDiagram-v2
    [*] --> Pending: order received
    Pending --> Confirmed: reserved and authorised
    Pending --> Failed: no stock, declined, too late
    Confirmed --> Packing: warehouse starts
    Confirmed --> Cancelled: customer cancels
    Packing --> Cancelled: item not found
    Packing --> Shipped: parcel left, money taken
    Shipped --> Delivered
    Delivered --> Returning: customer announces a return
    Returning --> Refunded: goods checked
    Failed --> [*]
    Cancelled --> [*]
    Refunded --> [*]
```

*Reading the diagram:* each arrow is a conditional update that names the old state. So messages that come twice or too late can't move a parcel backwards. Every change is also written to a history table: who, when, why. Customer service lives from it.

**Cancel against pack.** The customer clicks "cancel" while a worker takes the parcel from the list. Again two updates on one row:

```sql
UPDATE parcels SET state = 'cancelled' WHERE parcel_id = :p AND state = 'confirmed';   -- customer
UPDATE parcels SET state = 'packing'   WHERE parcel_id = :p AND state = 'confirmed';   -- warehouse
```

If the customer loses, the app says: "The parcel is already being packed. You can send it back free of charge." A cancellation releases the reservation (`reserved − 1`) and the amount on the card.

**Returns are a new process, not an undo.** The parcel comes back after days. Somebody opens it and decides: like new, used, or broken. Only "like new" increases `on_hand`. The refund is a new payment in the other direction ([case 11, 6.4](11_payment_system.md)). Many shops refund when the carrier scans the parcel, and carry the risk of an empty box for customers with a good history. That's a business rule, so keep it in one place.

**The shelf is always right.** `on_hand` is what we *believe*. Things get stolen, broken and put in the wrong place. Workers count parts of the warehouse every day, and a correction is an entry with a reason, like in a ledger. If a counted number is smaller than `reserved`, some confirmed orders can't be fulfilled. The system picks them (the newest first), and offers another warehouse, a later date or a refund.

### 6.7 The flash sale: 1,000 consoles, 1 million people

Now the special Friday. The console costs €399 instead of €499 from 12:00, one per customer. First calculate what happens if we do nothing. In the first second 500,000 clicks arrive. Each wants the same row, which serves 200 per second. The 1,000 units are gone after 5 seconds, but the other clicks are still waiting: 500,000 × 5 ms = **2,500 seconds**. They keep all database connections busy. So nobody in the whole shop can order anything for 40 minutes, not even a toothbrush.

The rule that follows: **the crowd must never reach the stock row.** We need to choose 1,000 people *before* the database, and answer everybody else from the CDN.

**How do we choose?**

| | First come, first served | Waiting room with random order | **Draw before the sale** |
|---|---|---|---|
| How | a counter gives out 1,000 tokens | everybody present at 12:00 gets a random place | people enter during 24 hours, places are drawn |
| Who wins? | the fastest connection, so robots | luck, but you must be there at 12:00 | luck |
| Peak at 12:00 | 500,000/s | high: all places are needed at once | small: the decision was made before |
| Feeling | excitement | tension | calm, less of an "event" |
| Good for | many units, little interest from robots | tickets ([DP-05](../03-assignments/DP-05_ticket_booking_ticketmaster.md)) | few units, a thousand people for each |

*Decision:* the draw, because there are a thousand people for each console. Amazon works in a similar way for some wanted products: customers [request an invitation](https://www.cultofmac.com/news/amazon-tries-invite-based-ps5-and-xbox-orders-amid-supply-chain-woes), and some of them get one, after checks such as the age of the account and earlier purchases (reported in 2022, when it started with consoles).

**Step by step**

| Time | What happens | Load |
|---|---|---|
| Thursday 12:00 | the sale page is published on the CDN. "Take part" creates one row `(sale, account)` | 1 M rows in 24 h; about 560/s, if half of them come within 15 minutes |
| Friday 11:30 | entries close. Robots are sorted out (see below) | |
| 11:35 | the draw: each entry gets `HMAC(key, sale + account)` and is sorted by this value. Position 1 to 1,000,000 | sorting a million numbers: a second or two |
| 11:40 | **the system itself reserves** the 1,000 units for positions 1 to 1,000, until 12:10 | 1,000 small transactions |
| 11:45 | positions are written as static files to the CDN | 1,000 files with 1,000 entries each |
| 12:00 | the page opens. Each browser loads the file with its own entry | 1 M requests, all at the CDN |
| 12:00–12:10 | 1,000 people see "Your console is reserved until 12:10" and buy | a few orders per second |
| 12:10 | unpaid reservations end. The next positions are called | see below |

**What just happened:** at 12:00 there is *no race any more*. The hard part has become a batch job that runs without hurry. The famous peak is a million downloads of small files, the thing that a CDN does best.

The **HMAC** is a hash with a secret key. Nobody can calculate their place in advance, or try out accounts until one has a good place. To show that the draw was honest, publish the hash of the key on Thursday and the key itself after the sale. Then everybody can check all positions.

**The units that come back.** Assume that 30 % of the called people don't buy. Then the rounds look like this:

| Round | People called | Units still free afterwards |
|---|---|---|
| 1 (12:00) | 1,000 | 300 |
| 2 (12:10) | 300 | 90 |
| 3 (12:20) | 90 | 27 |
| 4 (12:30) | 27 | 8 |
| 5 (12:40) | 8 | 2 |
| 6 (12:50) | 2 | 1 |

After an hour nearly everything is sold, and about 1,430 people were called. Later rounds can be shorter. Could we call 1,430 people at once? Only if we say "first 1,000 win" among them, and then 430 called people are disappointed in the worst moment. We keep the rounds, because a called person really has a console.

**How does a browser learn that it's called?** Not by asking our servers: 1 million browsers every 5 seconds would be 200,000 requests per second. Instead one small file on the CDN says `places_called: 1390`. The browser compares it with its own position. With a cache time of 5 seconds and 200 CDN locations, our servers answer 40 requests per second. The file also says what 999,000 people want to know: "All consoles are reserved. 12 may come back."

**At the door.** The order service checks for orders of this SKU: is there a reservation for this account? Without one, the answer is "no" from memory, without touching the stock row. The sale price is valid only with this reservation. So a link to the checkout in a forum is worthless.

**Robots.** With "first come, first served", a program clicks after perhaps 20 ms and a person after 500 ms. All 1,000 units go to programs. In a draw, speed is worth nothing. Only the **number of identities** counts. If somebody has 50,000 accounts among the million, they still get about 50 consoles. So we make identities expensive:

| Measure | What it stops | Side effect |
|---|---|---|
| account older than the announcement, with a real purchase | accounts created for this sale | new customers are excluded; give them a small separate part |
| one per account, per card and per delivery address | a hundred accounts of one person | families and student houses |
| captcha at the entry | simple programs | annoys everybody, and can be solved for money |
| check of the 1,000 winners by hand or by a model | groups with similar names, one address, one device | takes time, so draw early |

No measure is perfect. Together they raise the price of cheating above its profit.

**Protect the rest of the shop.** The sale gets its own small group of servers, its own limit of database connections, and a switch that turns the page into a static "please come back at 12:30". If everything about the sale fails, the toothbrush can still be ordered. This is a **bulkhead** ([lesson 12](../01-fundamentals/12_resilience_patterns.md)).

## 7. Failure modes and operations

| What breaks | What customers see | How we notice | What the system does |
|---|---|---|---|
| One partition of the stock | some products: "can't be ordered right now" | error rate per partition | standby takes over; other products continue |
| Payment provider | "We'll confirm your order soon" | orders in `pending` older than 1 min | hold reservations longer once; then offer another method |
| Order service crashes in mid-saga | the answer comes some seconds later | age of the oldest `pending` order | another instance continues from the stored state |
| Sweeper stands still | products look sold out although they aren't | oldest `held` reservation past its end | start it elsewhere; nothing is sold twice |
| Cart store: one replica | nothing | replica lag | writes go to the others, merge later |
| Cache | slower pages | hit ratio | serve old prices for some minutes, check at the checkout |
| Warehouse finds fewer units | "We're sorry, we can't deliver" | difference in counting | other warehouse, or cancel and apologise |

**Three checks that run all the time**

1. For each SKU: `reserved` = sum of all reservations in `held` and `confirmed`. A difference means that some program changed one without the other.
2. For each order: `confirmed` needs an authorisation, `shipped` needs a payment ([reconciliation](11_payment_system.md), once per hour).
3. An artificial customer orders a test product every minute, and cancels it.

**Before a sale day,** test with a copy of production: 500 orders per second, a payment provider that answers slowly, and one stock partition that fails in the middle. AWS reports that DynamoDB handled up to [192 million requests per second](https://aws.amazon.com/blogs/aws/all-the-numbers-amazon-prime-day-2026-powered-by-aws/) on Prime Day 2026 (23 to 26 June). Traffic of that kind isn't an accident but a date in the calendar. Use the date.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| cart: accept everything, newest change per line wins | one leader, strict | an unavailable cart costs sales | never for stock |
| conditional update in the database | lock or counter in Redis | one truth, one transaction | many thousand reservations per second for one SKU, and a team that can repair differences |
| reserve at "Buy now" | reserve in the cart | units are blocked for minutes, not days | flash sale: reserve at the admission |
| one row per SKU and warehouse | buckets everywhere | simple, exact "few left" | more than about 200 reservations/s for one SKU |
| orchestrated saga | events without a leader | "where is my order?" has one answer | very few, independent steps |
| take the money when the parcel leaves | at the order | no refunds for things we can't deliver | digital goods, or methods without authorisation |
| draw | waiting room | no peak, robots lose their speed | enough units for a good part of the crowd |
| apologise for lost units | keep a safety stock of 2 % | 2 % of all goods would never be sold | many sales channels with slow updates |

## Visualize it

What does one million people cost, layer by layer? The flash sale as a funnel:

```mermaid
flowchart TD
    P["1,000,000 people"] -->|"67 Gbit/s"| CDN["CDN"]
    CDN -->|"40 requests/s"| F["State file<br/>places called, units left"]
    P -->|"about 1,430 called people"| G["Door: reservation<br/>for this account?"]
    G -->|"no"| N["Short answer<br/>from memory"]
    G -->|"yes"| O["Order service,<br/>own small pool"]
    O -->|"1,000 confirmations"| S[("Stock: one row<br/>1,000 / 1,000")]
    O -->|"1,000 payments"| X["Payment service"]
    D["Draw at 11:35"] -->|"1,000 reservations<br/>at 11:40"| S
    D -->|"position files"| CDN
```

*Reading the diagram:* follow the width of the stream. A million at the top, 1,430 at the door, 1,000 at the stock row. Each layer exists to keep the next one calm. The arrow from the draw to the stock is the trick: it reaches the database twenty minutes before the crowd does.

## Common mistakes

- **Read, check, then write.** It works in every test with one user. → One conditional statement, and look at the number of changed rows.
- **Believing that a transaction is enough.** At `READ COMMITTED` both can read the same value. → Condition inside the `UPDATE`, or lock before reading.
- **Waiting for a negative number as an alarm.** The race leaves a clean 0. → Compare orders with stock.
- **Reserving in the cart.** → Reserve when the customer commits, and give every reservation an end.
- **Returning units without checking the state.** Sweeper and cancellation both return the same unit. → Only whoever changes the state returns it.
- **Calling the payment provider while the stock row is locked.** 2 seconds of lock mean one sale every 2 seconds. → Reserve, commit, then pay.
- **Buckets for a sale of 1,000 units.** One row is gone in 5 seconds. → Solve the crowd, not the row.
- **Showing the price from the catalogue on an old invoice.** → Copy the price into the order.

## Interview corner

**Q1. Your stock lives in a database with a leader and read replicas. Where does the "in stock" label come from, and where does the order check?**

<details><summary>Answer</summary>

The label comes from a cache or a replica and may be 10 seconds old. It is a hint for 30,000 page views per second. The order does a conditional update on the leader, because a replica can be behind and would sell units that are gone. If the label was wrong, the customer hears "just sold out" after the click. I would show "few left" below about 10 units, which prepares people for it.
</details>

**Q2. Two people buy the last unit. You have fixed the race. Who gets it, and is that fair?**

<details><summary>Answer</summary>

The one whose statement gets the row lock first. That is the order of arrival at the database, not the order of the clicks: a person with a slow connection loses. For normal products nobody cares. If fairness matters, I must define it before the database: a draw, or a queue that orders people by a rule that I can explain. A database lock is a tool for correctness, not for justice.
</details>

**Q3. Why not put all orders into a queue and process them one after the other?**

<details><summary>Answer</summary>

For one product this is a good idea: a queue per SKU with one worker needs no locks and can group 50 requests into one transaction. For the whole shop it's wrong, because a slow order would stop all others, and customers need an answer while they look at the screen. So: partition the queue by SKU, and only for products with a hot row. An order with three products then needs three queues, and I'm back at a saga.
</details>

**Q4. The order service crashes after the payment was authorised and before the order is confirmed. What happens?**

<details><summary>Answer</summary>

The order is stored as `pending`, together with the step that was started last. Another instance finds it after some seconds and repeats the step "authorise" with the same key. The payment service returns the stored result: authorised. Then the saga continues. If nobody picked it up for 10 minutes, the reservation would end. The saga then tries to reserve again, and if that fails, it cancels the authorisation. No money has moved at any point.
</details>

**Q5. Traffic is ten times higher than planned on Black Friday. What do you switch off first?**

<details><summary>Answer</summary>

I go from the outside to the inside. First personal recommendations and "recently viewed": static lists instead. Then live availability: 60 seconds of cache instead of 10. Then the search gets fewer filters. The cart and the order path stay as they are. If orders themselves become too many, I let people wait in front of the checkout, with a number. What I never switch off is the conditional update. A slow shop loses sales. A wrong one creates work for weeks.
</details>

**Q6. How would you show "only 3 left" correctly for everybody?**

<details><summary>Answer</summary>

I wouldn't try. Between the calculation and the moment when a person reads it, somebody may have bought one. Correct for everybody would mean a push to each open page for each sale, and it's wrong again a moment later. I show "few left" from a cache that is 10 s old. In a flash sale, the state file tells everybody the same number every 5 seconds. Exactness is needed at one place: when the unit is reserved.
</details>

## Exercises

### Exercise 1 — plan a sale (easy)

A shop sells 20,000 pairs of sneakers at 10:00. 200,000 people come, and every second person wants to buy in the first minute. One stock row takes 200 reservations per second. Is one row enough? How many buckets do you need? Would you use a draw?

<details><summary>Solution</summary>

100,000 people want to reserve within 60 s, that is about 1,670 per second. One row sells 20,000 pairs in 20,000 ÷ 200 = 100 s, and during this time a line of waiting requests builds up that blocks the connections. With 1,670 ÷ 200 = 8.4, take **10 buckets**: 2,000 per second, sold out after about 12 seconds.

But stock isn't per shoe, it's per **SKU**: 20,000 pairs in 20 sizes are 20 rows already, 1,000 pairs each. If the demand were equal, each row would get 83 per second, and one row per size would be enough. The demand isn't equal: if the three most wanted sizes get 15 % each, that is 250 per second for each of them. So 2 buckets for these sizes, 1 for the others.

A draw? One in five buyers gets a pair, not one in a thousand. A waiting room with random order is enough, and it keeps the character of an event.
</details>

### Exercise 2 — find the bug (medium)

A colleague writes this cancellation. What goes wrong, and when?

```sql
BEGIN;
SELECT state FROM reservations WHERE order_id = 'o7';          -- the program checks: 'held'? continue
UPDATE stock SET reserved = reserved - 1 WHERE sku = 'console';
UPDATE reservations SET state = 'cancelled' WHERE order_id = 'o7';
COMMIT;
```

<details><summary>Solution</summary>

It is the same race as in 6.2, in the other direction. The sweeper ends `o7` after the `SELECT` and before the last `UPDATE`. Both return the unit, so `reserved` is too low by one, and the shop can sell **one unit too many**. If `reserved` was 1, the `CHECK` stops the second transaction with an error. With other open orders, nobody notices.

There's a second problem: this program locks first the stock row and then the reservation. The sweeper does it the other way round. The two can block each other (deadlock).

The repair: first `UPDATE reservations SET state = 'cancelled' WHERE order_id = 'o7' AND state = 'held'`. If it changed one row, return the unit. If it changed none, somebody else has done it already.
</details>

### Exercise 3 — pick up in a store (medium)

The company has 200 stores. Customers want to order online and pick up the goods in a store after one hour. The stock numbers of the stores are wrong for about 5 % of the products, because people put things into the wrong shelf or carry them around. What changes?

<details><summary>Solution</summary>

- **Two kinds of truth.** In a warehouse, goods move only if the system says so. In a store, customers take goods from the shelf *before* they pay. So `on_hand` is an estimate.
- **Offer it only with a margin.** Show "available in this store" when the number is at least 3, not at 1.
- **Promise later.** The order is first `requested`. A worker looks for the item, puts it aside and scans it. Only then is the order `confirmed`, and the customer gets "ready for pick-up". Say so on the page: "We'll confirm within 30 minutes."
- **The reservation** still reduces the available number at once, so that online customers don't compete for one unit.
- **Not found?** Offer another store or a delivery from the warehouse, and set the number of this store to 0 until somebody has counted. Each failed search is a free correction of the data.
- **Not picked up within 3 days:** the reservation ends, and the goods go back to the shelf.
</details>

### Exercise 4 — the bundle (medium)

Marketing wants to sell "console + game" as a bundle, 1,000 bundles at a special price. Both products are also sold separately. How do you model it?

<details><summary>Solution</summary>

A bundle has no stock of its own in the warehouse, it consists of parts. So its availability is the minimum: `min(available console, available game)`.

- *Option 1: calculate.* An order for a bundle reserves one console and one game, in a fixed order of SKUs, all or nothing. Simple, always right. But separate sales can eat up the consoles, and the 1,000 bundles from the advertisement don't exist.
- *Option 2: set units aside.* Before the sale, 1,000 consoles and 1,000 games are reserved for a new SKU "bundle" with `on_hand = 1000`. Now a bundle is one row, and the promise of marketing is safe. After the sale, unsold bundles are split up again.

For an advertised number take option 2, for a permanent offer option 1. In both cases the order line stores the *parts* and how the price is divided between them. Otherwise nobody knows how much to refund when only the game comes back.
</details>

### Exercise 5 — a marketplace (hard)

Now other companies may sell too. Some send their goods themselves, and their stock numbers reach us every 15 minutes, as a file. The same seller also offers the goods in two other shops. What must change so that the customers' experience stays good?

<details><summary>Solution</summary>

- **We no longer own the truth.** The seller's stock can sink at any moment through the other shops. Our `on_hand` is a copy that is up to 15 minutes old. Our conditional update prevents that *we* sell a unit twice, but not that somebody else has already sold it.
- **Better data first:** offer sellers an API for changes, and accept the file only as the slow way. Keep a margin for file sellers: offer `reported − 2`, or only part of the units.
- **Merge correctly.** If the file says 10 and we sold 3 after the file was written, our number is 7. So the file needs a time, and we subtract our own orders since then. If we simply write 10, we have sold three units twice.
- **Confirmation in two steps.** The order is `pending` until the seller accepts it, for example within 24 hours. Authorise the card, take the money when the seller reports the shipment.
- **A wrong number has a price.** Measure per seller how many orders are cancelled because of missing goods. Above 2 %, show their offers lower or stop them. Technology can't make the numbers right, but incentives can.
- **Several sellers in one cart:** one order, one payment for the customer, but a parcel and a payout per seller. The split of the money is in [case 11](11_payment_system.md).
</details>

## Recap

- Catalogue and cart may be a little wrong, orders and stock may not. Give them different stores and different rules.
- A cart accepts every change. Store lines separately and keep tombstones, or deleted things come back.
- Read–check–write oversells in four of six orders, and the table still shows a clean 0. Check and change in **one** statement.
- A reservation has an end. "Confirmed", "expired" and "cancelled" are conditional updates on one row, so exactly one wins, and only the winner returns the units.
- A hot row serves about 1 ÷ lock time. Calculate first: for 1,000 units one row is enough, for 50,000 use buckets or rows per unit.
- The checkout is a saga: reserve, authorise, confirm, ship, take the money. No answer means unknown, not failed.
- A flash sale is a crowd problem. Choose the buyers before the database, reserve for them, and let the CDN talk to everybody else.

## Go deeper

- [Dynamo: Amazon's Highly Available Key-value Store (SOSP 2007)](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf) — the cart as the reason for a whole database design. Read sections 2 and 4.4.
- [We replaced Redis with MySQL for inventory reservations (Shopify, 2026)](https://shopify.engineering/scaling-inventory-reservations) — one row per unit, `SKIP LOCKED`, and the small mistakes on the way.
- [Flash Sale Engineering (SREcon16 Europe)](https://www.usenix.org/conference/srecon16europe/program/presentation/stolarsky) — a talk about surviving the crowd, from a company whose merchants do it every week.
- [Sagas (Garcia-Molina and Salem, 1987)](https://www.cs.cornell.edu/andru/cs711/2002fa/reading/sagas.pdf) — the original paper, short and readable.
- [PostgreSQL — Transaction isolation](https://www.postgresql.org/docs/current/transaction-iso.html) — what exactly happens when two updates meet.
- [Stripe — Place a hold on a payment method](https://docs.stripe.com/payments/place-a-hold-on-a-payment-method) — authorise now, take the money later, and how long that works.

**Next:** [case study 19 — Ad clicks and top-k](19_ad_clicks_and_top_k.md).
