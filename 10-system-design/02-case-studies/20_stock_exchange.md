# Stock exchange — one thread, one order of events, and the same news for everybody at the same moment

**10 · System design › Case studies · Lesson 20** · ~120 min · Level: Stretch · Prerequisites: [consistency and consensus](../01-fundamentals/08_consistency_cap_and_consensus.md), [distributed message queue](21_distributed_message_queue.md), [unique IDs and clocks](../01-fundamentals/19_unique_ids_and_clocks.md) · updated: 2027-01-02

> **Before you read:** take 45 minutes and design the system that brings buyers and sellers of shares together. 5,000 different shares, up to a million messages per second, an answer in 100 microseconds, and nobody may ever say "I was first, and you served somebody else".

## What you'll learn

- Work through an **order book** by hand: limit, market and cancel orders with **price–time priority**.
- Choose data structures that make each of these steps cheap.
- Explain why the fastest design uses **one thread** and no database.
- Put all events into **one numbered log**, and get recovery, a standby and an audit from it.
- Write **deterministic** code, and name the small things that destroy this property.
- Check risks *before* a trade, and know what happened to a company that didn't.
- Send market data to a thousand receivers in a fair way, and repair lost packets.
- Say where the microseconds go.

## Big picture

Think of an auctioneer in a small hall. People shout offers. The auctioneer hears them one after the other, never two at the same time, and writes each one down. If a buyer and a seller agree on a price, the hammer falls. Everybody in the hall hears it at the same moment.

Three things make this fair. There is *one* auctioneer, so there is *one* order. The rule who comes first is public. And nobody gets the news earlier than the others. An electronic exchange has to do the same, a million times per second.

Most systems in this course become fast by dividing the work among many machines. Here we go the other way: for each share, everything passes through a single thread. This sounds like a mistake, and it's the heart of the design.

| Property | Consequence |
|---|---|
| The *order* of requests decides who gets the money | no two servers may decide at the same time |
| A wrong result can't be taken back easily | the state must be reproducible, event by event |
| Load comes in bursts of milliseconds | the average says nothing; measure the worst 0.1 % |
| The customers are machines that compete | every microsecond and every metre of cable is noticed |

Two real numbers for the scale. India's National Stock Exchange reported [19.7 billion orders](https://www.angelone.in/news/market-updates/nse-sets-world-record-for-most-transactions-in-a-single-day) on one day, 5 June 2024, in 6 hours and 15 minutes. That is an average of 876,000 per second. And Martin Fowler described in 2011 how a [single thread](https://martinfowler.com/articles/lmax.html) of the London exchange LMAX processes 6 million orders per second.

**Try it yourself:** the [lab](20_stock_exchange_lab.ipynb) builds the order book of this lesson, tests it with random orders, replays its log, and measures its speed.

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| The exchange itself, or an app for private investors? | the exchange; its customers are about 200 brokers and trading firms, called **members** |
| How many shares and messages? | 5,000 shares, 500 million messages per trading day |
| How fast? | 100 µs from the arrival of an order to the answer (median), 200 µs at p99 |
| Which orders? | limit, market, cancel; "immediate or cancel" |
| What may be lost in a failure? | no confirmed order and no trade |
| What is more important, to be open or to be right? | **to be right.** Rather stop than calculate wrong |

**Functional requirements**

1. Accept, change and cancel orders.
2. Match buyers and sellers by **price–time priority**.
3. Report each trade to both sides.
4. Publish all changes of the book to everybody (**market data**).
5. Check limits before an order reaches the book.
6. Open and close the day with an auction.

**Non-functional requirements**

- **Fairness:** the order of arrival at our entrance decides, and the same news leaves for all at the same time.
- **Determinism:** the same input gives the same output, today and in an investigation three years later.
- **Recovery:** a standby continues within a second, without losing an event.

**Out of scope:** the app of a broker, the trading strategies, options and other products, the details of the law.

## 2. Estimates

A trading day has 6.5 hours = 23,400 s. Decimal units.

| Quantity | Calculation | Result |
|---|---|---|
| Messages, average | 500 million ÷ 23,400 s | 21,000/s |
| Messages, worst burst | assume 50 × average | **1 million/s** for some milliseconds |
| Log per day | 500 million × 50 bytes | **25 GB** |
| Open orders | 10 million × 100 bytes | 1 GB, fits into memory |
| Market data, one connection per receiver | 1 M/s × 50 bytes × 8 × 1,000 receivers | **400 Gbit/s** |
| Market data, sent once (multicast) | 1 M/s × 50 bytes × 8 | 0.4 Gbit/s |
| Replay of one engine's day | 50 million events at 1 M/s | **50 s** |

**What the numbers decide**

- **Everything fits into the memory of one server.** So a database in the critical path is only a brake.
- **The usual rule "peak = 3 × average" is wrong here.** When a piece of news appears, all machines react within the same millisecond. Plan for the burst.
- **One thread is enough, if a step takes about 1 µs.** We still divide the shares among 10 engines, 500 shares each. Shares don't depend on each other, so this division costs nothing. But a *single* share is never divided.
- **Sending market data 1,000 times is hopeless.** It must be sent once, and the network has to copy it.

A note on the shared numbers of this course. We usually take 0.5 ms for a round trip inside a data centre. Here the machines stand in one room, connected by one or two special switches, and the programs talk to the network card directly, without the operating system (*kernel bypass*). Then a message takes some microseconds. This costs money and flexibility, and normal systems don't need it.

## 3. API

Members keep a connection open for the whole day and send small binary messages. As text:

```text
NEW     { client_order_id, symbol, side: BUY, type: LIMIT, price: 1005, quantity: 200, valid: DAY }
CANCEL  { client_order_id }
REPLACE { client_order_id, new_price, new_quantity }

→ ACCEPTED  { client_order_id, order_id, seq }
→ REJECTED  { client_order_id, reason: "price too far from the market" }
→ TRADE     { order_id, trade_id, price: 1005, quantity: 200, remaining: 0, seq }
→ CANCELLED { order_id, seq }
```

- **`price: 1005` means 10.05.** Prices are integers in the smallest step, the **tick**. With floating-point numbers 0.1 + 0.2 isn't 0.3, and two equal prices might not be equal. Nasdaq's data format works in the same way: a price is an integer with [four implied decimal places](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification.pdf).
- **`client_order_id`** is chosen by the member. After a broken connection, they ask "what happened to my order 77?" instead of sending it again.
- **`seq`** is the number of the event in our log. It's the official truth about what came first.
- **`REPLACE` loses the place in the queue** if the price changes or the quantity grows. Otherwise one could reserve a good place with one share and make it large later.

## 4. Data model

The state is the **order book**, one for each share. It has two sides: buy orders (**bids**) and sell orders (**asks**). On each side, orders are sorted by price, and within one price by time.

| Structure | Content | Used for |
|---|---|---|
| price → queue of orders | all orders of one price (**price level**) in the order of arrival | matching from the front |
| best price per side | highest bid, lowest ask | the first question of each match |
| order ID → place in the queue | direct reference | cancelling without a search |

**What must be fast?** Most orders are cancelled again and never trade; assume 95 %. So *cancel* is the most frequent operation, not *match*. If each queue is a doubly linked list and a dictionary leads from the ID to its element, cancelling takes the same short time anywhere in the queue.

For the best price a sorted tree works. Real engines often use an **array** with one place per tick: the price 1,005 is at index 1,005. The next price is the neighbour in memory, and the processor cache loves it. This works because prices are integers in a limited range, and it's one more reason against floating-point numbers.

**What is stored on disk?** Only the log of incoming events, and a snapshot of the books now and then. There is no table of "current orders" in a database. Reports, statistics and the archive read the log and build whatever they need, later and elsewhere.

## 5. High-level design

```mermaid
flowchart TD
    M["Members"] -->|"orders"| G["Gateways<br/>login, format,<br/>risk checks"]
    G --> S["Sequencer<br/>gives each event<br/>its number"]
    S --> L[("Event log")]
    L --> E["Matching engine<br/>one thread per<br/>500 shares"]
    L --> H["Standby engine<br/>same input,<br/>same state"]
    E -->|"reports"| G
    E --> P["Market data<br/>publisher"]
    P -->|"multicast,<br/>lines A and B"| R["Everybody"]
    L --> X["Archive, supervision,<br/>clearing"]
```

*Reading the diagram:* there is one narrow place, the sequencer, and this is intended. Before it, many gateways work in parallel. After it, many readers follow the same log. In between, for a microsecond, there is exactly one line.

**The path of an order**

1. A gateway reads the message, checks the format and the limits of the member.
2. The **sequencer** gives it the next number and the official time, and writes it to the log. From now on its place in history is fixed.
3. The standby confirms that it has the event.
4. The matching engine takes the event, changes the book and produces results: accepted, trades, changes of the book.
5. The gateway sends the reports to the members involved. The publisher sends the changes to everybody.

**Is this just Kafka?** The idea is the same as in [case 21](21_distributed_message_queue.md): a log with one writer, offsets, readers that follow. The differences are the scale of time (microseconds instead of milliseconds) and that the log lives in memory first. In an interview you may say: "a partition per group of shares, and the matching engine is its only consumer".

## 6. Deep dives

### 6.1 The order book by hand

Prices are in cents. The book of one share at the beginning, best prices in the middle:

| Side | Price | Queue, oldest first |
|---|---|---|
| sell | 10.07 | S4: 500 |
| sell | 10.06 | S3: 300 |
| sell | **10.05** | S1: 200, S2: 100 |
| buy | **10.03** | B1: 100, B2: 400 |
| buy | 10.02 | B3: 500 |

The difference between the best prices is the **spread**, here 2 cents. Nobody trades, because no buyer pays what a seller wants. Now five events arrive:

**Event 1: buy 250, limit 10.05.** "I pay at most 10.05." The best seller wants 10.05, so they match. First S1 (it was there first) with 200, then S2 with 50. Two trades at 10.05. S2 keeps 50. The buyer has everything, and nothing stays in the book.

**Event 2: buy 200, limit 10.05.** S2 gives its last 50. The next seller wants 10.06, too much. So **the remaining 150 stay in the book** as a new buy order B5 at 10.05. Now the best bid is 10.05, and the best ask is 10.06.

**Event 3: sell 300, market.** "Sell at any price." Start at the highest bid: 150 to B5 at 10.05, then 100 to B1 at 10.03, then 50 to B2 at 10.03. The seller gets on average (150 × 10.05 + 150 × 10.03) ÷ 300 = **10.04**. A market order "walks" through the book: the larger it is, the worse its price.

**Event 4: sell 600, limit 10.03, immediate or cancel.** B2 has 350 left: one trade. The next bid is 10.02, below the limit. The remaining 250 are cancelled, because this order type never stays in the book.

**Event 5: cancel S3.** The dictionary leads directly to S3, and its price level 10.06 is empty now and disappears.

The book at the end:

| Side | Price | Queue |
|---|---|---|
| sell | **10.07** | S4: 500 |
| buy | **10.02** | B3: 500 |

**What just happened:** two rules decided everything. *Better price first; at the same price, older first.* And the price of a trade is always the price of the order that was **waiting** in the book. An order to buy at 10.10 would have paid 10.05 in event 1.

**Three rules that must hold after each event** (test them with random orders, as in the lab):

- The best bid is below the best ask. If they meet, somebody forgot to match. One says: the book is never *crossed*.
- Nothing appears or vanishes: quantity that came in = traded + cancelled + still in the book.
- No order trades at a price worse than its limit.

**Is time the only fair rule?** Some markets divide a trade by size instead (**pro rata**). Three orders wait at one price, in this order: 300, 100, 100. An order for 100 arrives. By time, the first one gets all 100. By size, they get 60, 20 and 20. Time rewards the fastest, size rewards the largest. The engine needs only another function for dividing one price level.

### 6.2 Why one thread?

Suppose we take eight threads for one share. Each match reads and changes the best price. So each thread must lock the book. A lock that several cores want often costs 100 ns and more each time, and waiting threads may be stopped and started again. The work itself needs less time than that. So eight threads are *slower* than one, and worse: the order in which they get the lock is accidental. Two runs with the same input would give different winners.

With one thread there's nothing to lock. The data stays in the cache of one core. And the order of the input *is* the order of the processing.

What one thread demands:

- **It never waits.** No disk, no network, no database, no lock in the loop. Everything slow is done by other threads, which are connected by a queue in memory. LMAX published its queue as the [Disruptor](https://lmax-exchange.github.io/disruptor/disruptor.html): a ring of prepared places, in which each writer and reader only moves its own number forward.
- **It gets its own core.** No other program may use it. The thread asks for new work all the time and never sleeps, as waking up takes microseconds.
- **No surprises from memory.** All objects are created in the morning and reused. A pause of the garbage collector of 20 ms would be 200 times our target.

**How far does it go?** At 1 µs per event, 1 million per second. Now a share is so popular that its messages arrive at 2 million per second for 5 ms. After that 5,000 events are waiting, and the last one waits **5 ms**, 50 times our target. Nobody is wrong, but everybody is late. You can't divide the share. What helps: make the step shorter, limit the number of messages per member and second, and do less in the engine. Everything that isn't matching (statistics, formats, reports) belongs to the readers of the log.

### 6.3 One log, and what you get for free

The sequencer writes events like these:

```text
seq 81,001   09:30:00.000412   NEW     B7  ACME  buy   200 @ 1005
seq 81,002   09:30:00.000413   CANCEL  S3
seq 81,003   09:30:00.000413   NEW     S9  ACME  sell  100 @ market
```

If the engine is a function that depends only on its input, then *the log is the exchange*. Start with empty books, feed it with all events, and you get every trade of the day again, in the same order with the same numbers. Four gifts:

1. **Recovery.** After a crash: load the last snapshot, and replay the rest. Our worst case is 50 seconds for a whole day. LMAX reports less than a minute for the same.
2. **A standby.** Another machine reads the same log and has the same state at any moment.
3. **An investigation.** "Why did I get this price at 10:14?" Replay until this number and look.
4. **Tests.** Run a new version with yesterday's log and compare all trades. This is the best regression test that one can have.

**Deterministic means: no hidden inputs.** These are the usual traps:

| Trap | Why it breaks the replay | Instead |
|---|---|---|
| reading the clock in the engine | at the replay it's another time | the sequencer puts the time into the event |
| "cancel all orders at 17:00" by a timer | the timer fires between other events than before | the timer sends an *event* to the sequencer |
| random numbers, fresh UUIDs | different each time | count, or use the `seq` |
| walking through a hash table | the order can depend on memory addresses | sorted or linked structures |
| several threads | accidental order | one thread |
| floating-point sums | other machine or compiler, other rounding | integers |
| a new version in the middle of the day | old events are treated by new rules | switch by an event: "from seq X on, rule 2" |

### 6.4 The standby, and who is allowed to speak

```mermaid
flowchart LR
    S["Sequencer"] -->|"seq 1, 2, 3, …"| E1["Engine 1<br/>publishes"]
    S -->|"the same"| E2["Engine 2<br/>calculates, silent"]
    E1 -->|"results 1 to 742"| O["Receivers:<br/>drop known numbers"]
    E2 -. "after the switch:<br/>results from 740 on" .-> O
```

*Reading the diagram:* both engines calculate everything. Only one sends its results. When engine 1 fails, engine 2 starts to speak. It doesn't need to load anything, because its books are up to date. It repeats its last few results to be safe. Each result has a number, so the receivers drop 740 to 742, which they know already.

**When is an order confirmed?** Only when the event is in the memory of *two* machines. If the sequencer confirmed earlier and then died, the member would have an order that nobody knows. The second copy costs some 10 µs in the same room. Writing to an SSD needs about 100 µs per step, so it can't be in the path. The disk gets the log in large blocks, a bit later. The risk: both machines lose power in the same second. So they have separate power supplies.

**And the second data centre?** At 30 km of distance, light in a glass fibre needs 0.3 ms for the way there and back. That is three times our whole budget. So the copy to the other site is asynchronous, and in a disaster some last milliseconds are missing there. The members know their confirmations, so both sides compare after such a switch. State this openly: *no loss within the building, a small, known loss between the cities.*

**Who decides that engine 1 is dead?** This is the dangerous part. If engine 1 is only slow and both speak, two different histories might appear. The usual protection: each engine has an epoch number, and receivers refuse the old one. In addition, the power of the old machine is cut off. And many exchanges let a *person* press the button: one minute of silence is better than two truths.

**A day without an exchange.** On 1 October 2020 the Tokyo Stock Exchange didn't trade at all. A memory module of a storage device was broken. That happens. A second device was waiting, but the automatic switch [didn't work as expected](https://www.jpx.co.jp/english/corporate/news/news-releases/0060/20201005-01.html). The [later report](https://www.jpx.co.jp/english/corporate/news/news-releases/0060/20201019-01.html) names reasons that interest us more than the hardware. The setting had been checked only against a product manual, and the manual was wrong. And there was no agreed rule for how to start again on the same day, with orders that had been accepted already. Three lessons: test the switch for real, with the power cable. Write down how to restart *before* you need it. And count your members into the plan, because they have state too.

### 6.5 Check before the trade

On 1 August 2012 the American company Knight Capital installed new software, and an old part of the code became active by mistake. In 45 minutes it sent [more than 4 million orders](https://www.sec.gov/news/press-release/2013-222) to the market while it tried to fill 212 orders of customers. The loss was [over $460 million](https://www.wilmerhale.com/en/insights/client-alerts/knight-capital-settles-rule-15c3-5-violations-with-sec-agrees-to-pay-12-million).

So every order is checked *before* it gets its number:

| Check | Example | Cost |
|---|---|---|
| Format and rights | known share, member may trade it | table lookup |
| Price corridor | at most 10 % away from the last price | one comparison |
| Size | at most 50,000 shares per order | one comparison |
| Rate | at most 5,000 messages per second and member | counter |
| Credit | sum of open orders and positions below the limit | add and compare |
| Trading with oneself | buyer and seller are the same firm | in the engine, as only it sees both sides |

**The credit check is the difficult one,** because it needs a state. If a member is connected to three gateways, and each one allows $10 million, then they can lose 30. Options: one place per member that counts everything; or the limit is divided among the gateways, 4 + 3 + 3; or the check is done behind the sequencer, in the engine itself, where there's one truth. We take the first: all connections of a member are checked by the same risk process. Members don't depend on each other, so this can be divided well.

The check is *careful*: a new order reserves its full value at once. When it's cancelled or filled at a better price, the rest is released. So the sum is too high for a moment, never too low.

**Two brakes for emergencies.** A **kill switch** cancels all orders of one member and blocks new ones; the member, their bank or the exchange can press it. And a **trading halt** stops a share whose price moves too fast. In the United States the [limits up and down](https://www.luldplan.com/) are calculated from the average price of the last five minutes, 5 % for the large shares.

### 6.6 The same news for everybody

Everyone may see the order book, because it's the product. Whoever gets a change 10 µs earlier can earn money with it. So fairness is a technical requirement here.

**Send once: multicast.** With normal connections (TCP) the server would send the same message 1,000 times, one after the other. The last receiver would always be the last. With **multicast** the server sends *one* packet to a group address, and the switches copy it to all ports at nearly the same time. Nasdaq's protocol says it in one sentence: each packet is transmitted [only once, regardless of the number of listeners](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/moldudp64.pdf).

**But multicast can lose packets,** and nobody notices on the sending side. Three parts make it reliable:

1. **Numbers.** Each message has the next number. Who sees 57 after 55 knows that 56 is missing.
2. **Two lines.** The same stream is sent twice, over separate networks, A and B. The receiver takes whichever comes first and drops the other one. Most gaps are closed in this way.
3. **Asking again, and snapshots.** A separate server sends missing numbers on request. Who has lost too much, or starts at noon, takes a snapshot "book at number 80,000" and applies everything after it.

Look at step 3 again: snapshot + log from its number. It's the same pattern as the recovery in section 6.3, and as a new database replica.

**Equal cables.** Firms place their computers in the same building (*co-location*). Light needs about 5 ns per metre of fibre, so 10 m more are 50 ns. Exchanges therefore give everybody the same length of cable, and the short ones are rolled up. The American exchange IEX uses this the other way round. It sends all orders through a long coil of fibre, which [delays them by 350 µs](https://www.sec.gov/files/rules/sro/iex/2020/34-90645.pdf). That matches about 70 km, and it takes the value out of being a few microseconds faster.

**Slow receivers.** A telephone app doesn't need 1 million changes per second. For such clients a service keeps the newest state and sends it five times per second. Old states in between are dropped. This is called *conflation*. It's right for prices, where only the newest counts, and wrong for trades, where each one counts.

### 6.7 Where do the microseconds go?

Our target is 100 µs at the median. A possible budget:

| Step | Time | What it contains |
|---|---|---|
| network card → gateway | 5 µs | kernel bypass; the normal way through the operating system costs 20 to 50 µs |
| gateway: format and risk | 10 µs | all data in memory |
| gateway → sequencer | 5 µs | one switch, one cable |
| number, and copy to the standby | 15 µs | wait until the standby has the event |
| matching | 2 µs | the actual work |
| publish | 5 µs | |
| report back to the member | 8 µs | |
| **sum** | **50 µs** | half of the target is reserve for waiting |

**What just happened:** the matching itself, which everybody optimises first, is 4 % of the time. Most of it is transport and waiting. So measure each step with a time stamp in the message before you improve anything.

**Measure the tail, and measure it honestly.** A median of 50 µs is worthless if 1 of 1,000 orders takes 20 ms, because this happens exactly in the busy milliseconds that matter. And there's a trap in testing. A test program sends an order, waits for the answer, and sends the next. If the system stops for 20 ms, the program stops too, and records *one* slow answer, although thousands of real orders would have arrived in this time. This error is called *coordinated omission*. Send at fixed times, and count from the planned moment.

### 6.8 Opening auction, end of the day, and the money

**The opening.** Overnight, news has arrived and thousands of orders have been collected. If continuous matching simply started, the first price would depend on who comes first. Instead there is an **auction**: orders are collected, and then *one* price is chosen at which the most shares change hands.

| Price | Buyers who pay at least this | Sellers who accept this | Traded |
|---|---|---|---|
| 10.02 | 900 | 300 | 300 |
| 10.03 | 900 | 300 | 300 |
| **10.04** | 500 | 500 | **500** |
| **10.05** | 500 | 500 | **500** |
| 10.06 | 200 | 800 | 200 |

The orders behind it: buy 200 at 10.06, 300 at 10.05, 400 at 10.03; sell 300 at 10.02, 200 at 10.04, 300 at 10.06. Two prices reach 500. A second rule decides, for example the one that is nearer to yesterday's closing price. *All* trades have this one price. The same is done in the evening, because the closing price is used for funds and indexes.

**After the trade.** A trade is a promise: you deliver shares, I deliver money. Between the two stands the **clearing house**, which becomes the seller to each buyer and the buyer to each seller. So if one firm goes bankrupt, the others still get their shares. It also adds up: who bought 1,000 and sold 900 of the same share during the day must settle only 100. This *netting* saves most of the transfers. The **settlement**, the real exchange of shares and money, follows days later. The United States changed from two days to one in May 2024, and the European Union [plans the same for October 2027](https://www.esma.europa.eu/press-news/esma-news/esma-proposes-move-t1-october-2027).

For us this means: none of it belongs into the fast path. Clearing reads the log, has hours instead of microseconds, and works with databases and ledgers as in [case 11](11_payment_system.md).

## 7. Failure modes and operations

| What breaks | What members see | How you notice | What the system does, and you |
|---|---|---|---|
| A matching engine dies | a pause below one second for 500 shares | no heartbeat, or the results stop | the standby speaks, the old one is locked out by its epoch |
| Both engines calculate different results | nothing yet | they compare a checksum of the books every 1,000 events | **halt the shares**, find the cause in the log |
| An event crashes the engine | the standby crashes too, at the same event! | both die within a microsecond | halt; take the event out by a documented decision; repair |
| A gateway dies | connections of some members break | heartbeat | members connect to another one and ask for the state of their orders |
| A member sends nonsense very fast | other members become slower | messages per member | rate limit, then the kill switch |
| Line A of the market data is down | nothing, B is there | gap counters of the receivers | repair in the evening |
| The clock of the sequencer jumps | wrong times in the log | comparison with two other clocks | the order stays right, because `seq` decides and not the time |
| Wrong software was installed | wrong trades | comparison with yesterday's replay, *before* the opening | go back to the old version; trades can only be cancelled by the rules of the exchange |

The third row deserves a second look. Determinism has a dark side: **a standby doesn't protect against errors in the program.** Both copies make the same mistake at the same moment. Against this only tests help, a replay with many old days, and checks at the entrance.

**Operations follow the clock.** An exchange has a great advantage over most systems: it's closed at night. Snapshots, new versions, tests and tidying are done then. In the morning: load the members and limits, replay yesterday as a test, then open.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| one thread per group of shares | many threads with locks | faster, and the same result each time | the work per event is long and independent |
| state in memory, log as the truth | database transactions | 1 µs instead of milliseconds | some hundred orders per second: take a database |
| sequencer first, then matching | each gateway gives time stamps | one order without comparing clocks | – |
| copy in a second memory before the confirmation | write to disk first | 15 µs instead of 100 | no second machine with its own power |
| asynchronous copy to another city | synchronous | physics: 0.3 ms for 30 km | settlement systems that have time |
| multicast | one connection per receiver | the same moment for all, 1,000 times less traffic | receivers on the internet |
| price–time | pro rata | simple, rewards better prices and early orders | markets in which the sizes matter more |
| halt when in doubt | continue | a wrong trade is worse than none | shops, social networks: nearly everything else |

The last row is the reason why this case is special. In [case 18](18_online_shop_and_flash_sales.md) we accept an order although we aren't sure about the stock, and apologise later. Here this isn't allowed.

## Visualize it

Event 1 of section 6.1 on its way through the whole system. Look at the moment of the confirmation, and at who hears what when:

```mermaid
sequenceDiagram
    participant M as Buyer
    participant G as Gateway
    participant S as Sequencer
    participant B as Standby
    participant E as Engine
    participant A as All members
    M->>G: NEW buy 250 at 1005
    G->>G: limits fine, reserve 2,512.50
    G->>S: order
    S->>S: seq 80,990, time
    S->>B: seq 80,990
    B-->>S: have it
    S->>E: seq 80,990
    E->>E: 200 from S1, 50 from S2
    E->>A: two trades, S2 has 50 left
    E->>G: report for the buyer
    G-->>M: ACCEPTED, 2 × TRADE
    S-)S: log to disk, in blocks
```

*Reading the diagram:* before the line "have it" the order doesn't exist, and after it nothing can make it disappear. The engine doesn't ask anybody anything. And the buyer learns about the trade at about the same time as all the others; some exchanges even make sure that the public message leaves first.

## Common mistakes

- **Using a database transaction for each match.** → Memory and a log; the database gets a copy later.
- **Scaling one share over several servers.** → Divide by share. One share has one order of events.
- **Prices as floating-point numbers.** → Integers in ticks.
- **Trusting time stamps of different gateways for the order.** Their clocks differ by microseconds, and so do the orders. → One sequencer.
- **Reading the clock in the engine.** The replay gives other results. → Time is a part of the event.
- **"We have a standby, so we're safe."** → Not against a bug, and not if nobody has ever tested the switch.
- **Optimising the matching algorithm first.** → It's 4 % of the time. Measure the whole way.
- **Forgetting cancels.** They are most of the messages. → Dictionary from ID to the place in the queue.

## Interview corner

**Q1. Why not Kafka plus a few consumers?**

<details><summary>Answer</summary>

The structure is right: one partition per group of shares and one consumer, so there's one order, a replay and a standby. The latency isn't: a write that is confirmed by several brokers takes milliseconds, and we have 100 µs. For a market that needs 10 ms, such as many crypto exchanges or an internal auction, I'd take exactly this and save a lot of work. What I must add myself: the consumer writes its results with the offset of the input, so that a repeated event doesn't create a second trade.
</details>

**Q2. Two orders arrive at two gateways at the same moment. Who is first?**

<details><summary>Answer</summary>

"The same moment" doesn't exist for two machines, because their clocks always differ a little. The sequencer decides: who gets the lower number is first. So the exchange must define what counts, and make the ways equal: the same cable length, the same type of gateway, no gateway with less load than the others. Some exchanges take a time stamp in the switch at the entrance. Then the sequencer waits some microseconds and sorts by this stamp. That's fairer and a little slower.
</details>

**Q3. How do you install a new version without endangering the trading?**

<details><summary>Answer</summary>

First in the test: the new version reads the logs of the last 20 days, and its trades must be the same as the real ones, except where a rule was changed on purpose. Then at night, never during the day. In the morning it runs as the silent standby next to the old version for some days, and both compare their results. Then the roles are exchanged, and the old version stays as the standby, so that we can go back. A changed rule is switched on by an event in the log, so that a replay knows when it began.
</details>

**Q4. One share suddenly gets half of all messages. What happens?**

<details><summary>Answer</summary>

Its engine falls behind, and with it the 499 other shares of this group. In the short run the queue grows, and latency with it, but nothing becomes wrong. I can move the quiet shares of this group to another engine, by an event in the log: "from seq X on, share Y belongs to engine 7", with a snapshot of the book. I can't divide the hot one. So rate limits per member matter, and above all a short step per event. If the price moves too fast, the halt stops the trading anyway, and the opening auction starts it again.
</details>

**Q5. A broker app for 10 million private customers asks for your market data. What do you give them?**

<details><summary>Answer</summary>

Not the raw stream. Multicast doesn't work over the internet, and a phone needs the newest price, not each change. I build a service that reads the stream, keeps the newest state per share, and sends at most five updates per second over WebSockets, only for shares that are open on the screen. If 1 million users look at the same share, all get the same message, so it's a fan-out as in the live chat of [case 16](16_live_video_zoom_and_twitch.md). The app shows the time of the price. An order from the app still gets the real market price, not the one on the screen.
</details>

**Q6. How do you prove years later that a trade was right?**

<details><summary>Answer</summary>

With the log, the version of the program, and the configuration of that day. I load the snapshot of the evening before, replay until the number of the order, and show the book as it was at this moment. So the archive needs all three, not only the log. To show that nobody changed the log later, each block contains the hash of the block before, and the last hash of each day is given to somebody outside, such as the supervisor.
</details>

## Exercises

### Exercise 1 — continue by hand (easy)

A book contains: sell 20.10: X 100, Y 300; sell 20.12: Z 200. Buy 20.08: U 150. Three events arrive: (a) buy 350, limit 20.11. (b) sell 100, limit 20.08. (c) buy 300, market. Give all trades and the book at the end. What average price does the buyer in (c) pay?

<details><summary>Solution</summary>

(a) X 100 at 20.10, then Y 250 at 20.10. Y keeps 50. The buyer has all 350, and nothing stays in the book.
(b) The best bid is U at 20.08: trade 100. U keeps 50.
(c) Y 50 at 20.10, then Z 200 at 20.12. That's 250. The book has no more sellers, so the last **50** get nothing and are cancelled; a market order has no price at which it could wait.

Average: (50 × 20.10 + 200 × 20.12) ÷ 250 = **20.116**. Book at the end: no sellers, buy 20.08: U 50. An empty side is a normal state, and a good test case.
</details>

### Exercise 2 — find the hidden inputs (easy)

An engine contains these lines. Which ones break the replay, and how would you repair them?

```text
1  trade_id = uuid4()
2  if now() > order.valid_until: reject(order)
3  for order in set(level.orders): match(order)
4  fee = price * quantity * 0.0003
5  next_trade_number += 1
```

<details><summary>Solution</summary>

- **1 breaks it.** A new random number in each run. Use `next_trade_number`, or event number plus position.
- **2 breaks it.** The clock is a hidden input. Compare with the time *in the event*.
- **3 breaks it.** The order within a set isn't defined, and with it who trades first. This is also wrong in the first run, because time priority is lost. Use the queue.
- **4 is dangerous.** The result may depend on the rounding of the machine, and sums of such fees drift. Calculate with integers, and define the rounding: `price * quantity * 3 // 10_000`. Better: not in the engine at all.
- **5 is fine.** The counter depends only on the events before. It must be part of the snapshot.
</details>

### Exercise 3 — the gap (medium)

A receiver of market data gets: line A: 1, 2, 4, 5, 8. Line B: 1, 3, 4, 6. Which numbers does it have, what is missing, and when should it act? What may it do with message 4 before message 3 has arrived? Describe the rule in words.

<details><summary>Solution</summary>

Together: 1, 2, 3, 4, 5, 6, 8. Missing is **7**. Numbers 3 and 6 came only on B, and 2, 5 and 8 only on A. So each line has closed gaps of the other one.

Rule: keep `next`, the next expected number. If it arrives, apply it, and then everything that waits behind it. Larger numbers wait in a buffer, smaller ones are dropped. So 4 must wait for 3: applying a change to a wrong book gives a wrong book. When a gap is open, wait for a very short time, because the other line is often only a few microseconds later. Then ask the repair server for 7. If the gap is large, or the answer takes too long, take a snapshot and continue from its number.

In the meantime the program must *know* that its book is old. A careful trading firm withdraws its own orders during a gap.
</details>

### Exercise 4 — a shop that calls itself an exchange (medium)

A platform for used concert tickets wants "an exchange with an order book". 2,000 events, 50 orders per second at peak. A colleague proposes the design of this lesson. What do you answer, and what would you build?

<details><summary>Solution</summary>

50 orders per second are 20,000 times fewer than our burst. Kernel bypass, multicast and engines in memory would be expensive toys. What the platform does need from this lesson: clear priority rules, one order of events per book, integer prices, and a history of events.

Design: a relational database. One transaction per order: lock the row of the event (`SELECT … FOR UPDATE`), read the best opposite orders from an index on (event, side, price, time), write trades, write the order. At about 5 ms per transaction, one event can handle 200 orders per second, and different events work in parallel. Every step is also written to an `events` table in the same transaction: history and audit.

When would it have to change? If a single event gets more than some hundred orders per second. Then a log with one consumer per partition (answer Q1) is the next step, and it's still far away from an exchange.

One thing is harder than for shares: the seats differ. Row 1 isn't the same as row 30. So orders must name a category, or buyers choose single offers, and then it's a market place and not an order book.
</details>

### Exercise 5 — a limit over two engines (hard)

Members may have at most $10 million of open orders, over all shares. But the shares are divided among 10 engines. Design the check so that it's never exceeded, adds at most a few microseconds, and survives the failure of a risk process.

<details><summary>Solution</summary>

- **One place per member.** All orders of a member pass the same risk process, whatever the share. Divide the members, not the shares. 200 members on 4 processes, each with one thread: no lock.
- **Reserve, then release.** New order: `open + price × quantity ≤ limit`? Then add it and pass it on. The reports of the engines (trade, cancel) come back to the risk process and change reserved amounts into positions, or release them. So the value is always careful: it contains orders that are still on their way.
- **Market orders have no price.** Take the worst allowed one: the upper end of the price corridor.
- **Failure.** The risk process is deterministic too. Its input is the stream of orders and reports, its state a few hundred numbers. But the orders haven't been numbered yet when they reach it. Two ways: (1) it writes its own small log with a standby, before it passes the order on, or (2) after a failure it rebuilds its state from the official event log, in which all accepted orders and results are. What it had checked but not yet passed on was never confirmed, so the member asks again. We take (2), as it costs nothing in the fast path. During these few seconds, orders of its 50 members are refused.
- **A second net.** The engine or a reader of the log adds up the same sums independently and raises an alarm if they differ. Checks of money should never depend on a single program.

The alternative, dividing $10 million into $1 million per engine, is simple and never exceeds the limit. But a member who trades a single share can then use only a tenth of the credit. This can work if the shares of the limit are moved once per second according to use.
</details>

## Recap

- Order book: better price first, then older first. The waiting order sets the price of the trade.
- After each event: the book isn't crossed, no quantity appears or vanishes, and no limit is broken. Test this with random orders.
- One thread per share is faster than many, because there's nothing to lock, and it's the only way to a repeatable result.
- **The numbered log is the truth.** Recovery, standby, investigation and tests are all a replay.
- Deterministic code has no hidden inputs: no clock, no randomness, no accidental order.
- Confirm when two machines have the event in memory. Between cities the speed of light forces a small, known risk.
- A standby copies your bugs perfectly. Checks at the entrance and replays of old days protect against these.
- Market data is sent once, by multicast, with numbers, two lines and a repair server.

## Go deeper

- [The LMAX Architecture (Martin Fowler, 2011)](https://martinfowler.com/articles/lmax.html) — one thread, event log, replay: the classic description of this design.
- [LMAX Disruptor: technical paper](https://lmax-exchange.github.io/disruptor/disruptor.html) — why queues with locks are slow, explained with the processor cache.
- [Multicast and the Markets (Signals and Threads, 2020)](https://signalsandthreads.com/multicast-and-the-markets/) — a podcast with transcript. An engineer who built early electronic exchanges explains the sequencer in simple words.
- [How to Build an Exchange (Jane Street, video)](https://www.youtube.com/watch?v=b1e4t2k2KJY) — the same ideas in an hour, with diagrams.
- [Nasdaq TotalView-ITCH specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHSpecification.pdf) — real messages of a real exchange. With them you could rebuild the book of each share.
- [MoldUDP64 protocol](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/moldudp64.pdf) — five pages on numbered packets and asking again.

**Next:** [case study 21 — Distributed message queue](21_distributed_message_queue.md).
