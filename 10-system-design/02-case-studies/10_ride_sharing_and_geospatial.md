# Ride sharing and geospatial — who is near me, and who gets the ride?

**10 · System design › Case studies · Lesson 10** · ~95 min · Level: Core · Prerequisites: [estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [consistency](../01-fundamentals/08_consistency_cap_and_consensus.md), [transactions](../../02-core-cs/01-databases/11_transactions_and_concurrency.md) · updated: 2026-12-26

> **Before you read:** set a timer to 45 minutes and design it yourself. The task in one sentence: *"Design a service that finds a driver nearby for a passenger, within seconds, and follows the ride to its end."*

## What you'll learn

- Take in **150,000 position updates per second**, and see why they don't belong in your main database.
- Explain **geohash, quadtree and hexagonal cells (H3)**, and choose between them.
- Avoid the **border problem**: two people 200 metres apart whose cells have nothing in common.
- Match drivers and riders in small **batches**, and show when "nearest driver first" is wrong.
- Guarantee that a driver is **never booked twice**, even when messages are lost.
- Model a trip as a **state machine** whose changes are safe against races.
- Handle a stadium that empties, and a server that forgets all positions.

## Big picture

Remember the dispatcher of an old taxi company: a map on the wall, a pin for every car, and a phone. A caller says "I'm at the station". The dispatcher looks at the pins *around the station*, not at all pins, calls one driver by radio, waits for a "yes", and writes the ride into the book. If a driver has a flat tyre, the dispatcher moves on to the next.

Our system has the same three parts: the **map with pins** (where is everybody now?), the **dispatcher** (who gets whom?), and the **book** (what has been agreed?). The central idea of this lesson is that they need *different* kinds of storage:

| Part | Data | If it is lost | If it is slightly wrong |
|---|---|---|---|
| map | current positions, replaced every 4 seconds | complete again 4 seconds later | harmless |
| book | trips, driver states, money | a disaster | a driver with two passengers |

What makes this system special: every query asks "near" instead of "equal", and most databases are built for "equal". The things we search for are moving. And two sides, who both have a will of their own, must agree on one contract within seconds.

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| How many rides? | 10 million per day in 300 cities; the largest city has 10 % of everything |
| How many drivers? | 200,000 online on average, 600,000 at peak |
| Which rides? | one passenger group per car, start now; shared rides come later |
| Can a driver refuse? | yes, or not answer at all |
| Do we have road maps? | yes, a road network with typical speeds; building it is not our task ([case 17](17_maps_and_navigation.md) explains road graph, routes and arrival times) |

**Functional requirements**

1. A passenger sees cars nearby, a price, and an arrival time.
2. A passenger requests a ride; the system finds a driver, who accepts or declines.
3. Both see each other's position until the pick-up, and the trip's status until the end.
4. Both can cancel, with clear rules.

**Non-functional requirements**

- **Matching:** if there are free drivers nearby, one has accepted within 45 s for 95 % of the requests.
- **Correctness:** a driver never has two trips at once; a trip never has two drivers.
- **Freshness:** a displayed position is at most 10 s old.
- **Availability:** 99.99 % for running trips. A failure in one city must not stop another one.
- **Privacy:** position histories are among the most sensitive data there are.

**Out of scope:** payment (see [case 11](11_payment_system.md)), ratings, navigation, driver registration.

## 2. Estimates

We use 1 day ≈ 10⁵ s, peak = 3 × average, and decimal units.

| Quantity | Calculation | Result |
|---|---|---|
| ride requests | 10 M ÷ 10⁵ | 100/s, **300/s at peak** |
| busy drivers | 10 M × 20 min (5 to the pick-up, 15 of driving) ÷ 10⁵ s | 120,000 on average: 60 % of those online |
| position updates | one per 4 s and driver | 50,000/s, **150,000/s at peak** |
| incoming position data | 150,000 × 100 bytes | 15 MB/s |
| *current* positions | 600,000 × 100 bytes | **60 MB** |
| position history | 50,000/s × 10⁵ s × 100 bytes | 0.5 TB per day |
| "cars near me" queries | 10 per ride | 1,000/s, 3,000/s at peak |
| trip data | 10 M × 5 KB | 50 GB per day, 18 TB per year |
| database transactions | 8 per ride | 800/s, **2,400/s at peak** |
| open connections | 600,000 drivers + 360,000 passengers with a ride | about **1 million** |

A reality check: Uber reported 4.06 billion trips for the third quarter of 2026, deliveries included ([quarterly report](https://www.sec.gov/Archives/edgar/data/0001543151/000154315126000041/uber-20260930.htm)). That is about 44 million per day, so we design for roughly a quarter of it.

**What the numbers decide**

- **Positions are tiny but restless.** 60 MB fit into any phone. But 150,000 writes per second are far more than one relational database takes (a few thousand). So keep them in memory, partitioned, and don't write each one to a disk before answering.
- **Trips are few but precious.** 2,400 small transactions per second at peak are near the limit of one relational database, and nicely spread over ten regions they are only 240 each. So we can afford real transactions exactly where correctness matters.
- **Nobody in Lisbon needs a driver from Lima.** The problem falls apart into cities. That is a gift: we get partitioning *and* isolation of failures from the same cut.

## 3. API

Positions flow over a connection that stays open ([WebSocket or gRPC stream](../../02-core-cs/03-networking/07_apis_rest_grpc_graphql_websockets.md)); everything else is request and response.

```text
driver stream  → { "seq": 8812, "lat": 12.9756, "lon": 77.6050, "accuracy_m": 9,
                   "speed": 7.4, "measured_at": "…" }                  every 4 s
driver stream  ← { "offer_id": "o_9", "pickup": …, "eta_s": 180, "fare": …, "expires_at": "…" }

POST /v1/quotes                  { "from": …, "to": … }
     → { "quote_id": "q_7", "fare": …, "pickup_eta_s": 240, "valid_until": "…" }
POST /v1/trips                   Idempotency-Key: 5f0c…    { "quote_id": "q_7" }
     → 201 { "trip_id": "t_55", "state": "matching" }
POST /v1/offers/{offer_id}/accept          → 200 trip details   | 409 offer is gone
POST /v1/trips/{trip_id}/events            { "event": "arrived" | "started" | "completed", "at": "…" }
POST /v1/trips/{trip_id}/cancel
GET  /v1/trips/{trip_id}                   → the truth, for every client that isn't sure
```

- `seq` lets the server ignore a position that arrives late, after a newer one.
- The **quote** fixes the price for a few minutes. Without it, the price could change between looking and tapping.
- The **idempotency key** stops a nervous thumb from ordering two cars ([lesson 10](../01-fundamentals/10_api_design.md)).

## 4. Data model

```mermaid
erDiagram
    DRIVERS ||--o{ OFFERS : "receives"
    TRIPS ||--o{ OFFERS : "is offered in"
    TRIPS ||--o{ TRIP_EVENTS : "has history"
    DRIVERS {
        string driver_id PK
        string city_id
        string state
        string offer_id
        datetime offer_until
        string trip_id
    }
    TRIPS {
        string trip_id PK
        string city_id
        string rider_id
        string driver_id
        string state
        string quote_id
    }
    OFFERS {
        string offer_id PK
        string trip_id
        string driver_id
        string result
    }
    TRIP_EVENTS {
        string trip_id PK
        int seq PK
        string event
        datetime at
    }
```

| Data | Store | Why | Alternative |
|---|---|---|---|
| current positions | memory of the **location service**, one partition per city | 150,000/s, worthless after seconds | Redis with its geo commands: less code, one more network hop |
| drivers' states, trips, offers | relational database per region | two rows must change together | a key–value store with conditional writes; then you build the transaction yourself |
| position history | log, then columnar files | written in bulk, read by analysts and for disputes | not in the trip database: 0.5 TB per day |
| road network | read-only files in the memory of the ETA service | changed once a day, read constantly | |

Note that the *driver's state* is in the database, not only on the map. The map says "driver 7 is probably here and free". The database decides.

Finished trips move to cheaper storage after 30 days, which keeps the busy tables at about 1.5 TB in total, 150 GB per region.

## 5. High-level design

**The location path** is wide, fast and forgetful:

```mermaid
flowchart TD
    D["Driver app"] -->|"position every 4 s"| G["Connection servers"]
    G <-->|"all positions in,<br/>awaited cars out"| L["Location service<br/>cells in memory"]
    G -->|"batches"| K["Event log"]
    K --> H[("History<br/>columnar files")]
    K --> T["Traffic speeds<br/>per road"]
    T --> E["ETA service<br/>road network"]
    G -->|"live position"| P["Passenger app"]
```

**The request path** is narrow, careful and never forgets:

```mermaid
flowchart TD
    P["Passenger app"] -->|"1 quote, 2 request"| TS["Trip service"]
    TS --> DB[("Regional database<br/>trips, drivers")]
    TS -->|"3 match this trip"| M["Matcher<br/>one per city"]
    M -->|"4 nearby?"| L["Location service"]
    M -->|"5 by road?"| E["ETA service"]
    M -->|"6 claim driver"| DB
    M -->|"7 offer"| G["Connection servers"]
    G -->|"8 accept"| TS
    TS -->|"trip events, outbox"| Q["Payment, receipts,<br/>notifications"]
```

1. The passenger gets a quote: route, arrival time, price.
2. The request creates a trip in state `matching`.
3. The matcher of this city takes it into its next batch.
4. The location service returns free drivers in the cells around the pick-up point.
5. The ETA service calculates driving times for the best 20 of them.
6. The matcher claims a driver in the database (deep dive 6.4).
7. The driver's phone shows the offer for 15 seconds.
8. "Accept" changes trip and driver in one transaction. Everything else (receipt, payment, message to the passenger) follows from events ([outbox](../01-fundamentals/09_message_queues_and_streaming.md)).

The million connections need no new idea: [case 05](05_chat_and_messaging.md) handles 40 million, with about 200,000 per server. Five servers would do; we take ten, spread over the regions.

## 6. Deep dives

### 6.1 Who is near? From coordinates to cells

The naive query compares the passenger with all drivers of the city, for each request. An ordinary index doesn't rescue us: an index on latitude finds a strip around the whole city, and an index on longitude finds another one. We need one key that contains *both* directions.

The common trick: cut the map into **cells**, give each cell an ID, and store the drivers per cell. "Near" becomes "equal": look into a handful of cells.

**Geohash** cuts the world in half again and again, alternately east–west and north–south. Each cut gives one bit: 1 for the eastern (or northern) half. Five bits make one letter:

```python
ALPHABET = "0123456789bcdefghjkmnpqrstuvwxyz"


def geohash(lat, lon, length):
    lat_range, lon_range = [-90.0, 90.0], [-180.0, 180.0]
    text, value, bits = "", 0, 0
    while len(text) < length:
        use_lon = (len(text) * 5 + bits) % 2 == 0          # start with longitude, then alternate
        rng, x = (lon_range, lon) if use_lon else (lat_range, lat)
        middle = (rng[0] + rng[1]) / 2
        value = value * 2 + (x >= middle)                  # 1 = upper half
        rng[0 if x >= middle else 1] = middle              # keep the half that contains x
        bits += 1
        if bits == 5:
            text, value, bits = text + ALPHABET[value], 0, 0
    return text
```

`geohash(12.9756, 77.6050, 7)` is `tdr1vfn`, a cell in Bengaluru. Each further letter makes the cell smaller. So all points in the cell `tdr1vf` share this beginning, and any database with a sorted index can find them with a range query. That is the charm of geohash. The cells (at the equator):

| Letters | Width × height |
|---|---|
| 5 | 4.9 × 4.9 km |
| 6 | 1.2 × 0.6 km |
| 7 | 153 × 153 m |

**The border problem.** Three points in Greenwich, London, near the zero meridian:

| Point | Geohash |
|---|---|
| A: 51.4779, −0.0015 | `gcpuzgq` |
| B: 51.4779, +0.0015 | `u10hb53` |
| C: 51.4779, +0.0500 | `u10hc5k` |

A and B are **208 metres** apart and share *not a single letter*, because the very first cut runs between them. B and C share four letters and are 3.4 km apart. So a common prefix means "near", but a different prefix does **not** mean "far". This happens in weaker form at every cell border, everywhere.

The solution is the same for all grids: search the cell of the passenger **and all its neighbours**, then calculate the real distances and throw away what is too far. For a square grid that makes 1 + 8 cells. (Redis does exactly this: its geo commands store a 52-bit geohash as the score of a sorted set and check [1 + 8 areas](https://redis.io/docs/latest/commands/geoadd/).) The search radius must not be larger than the *shorter side* of a cell. Otherwise you miss drivers behind the neighbour.

### 6.2 Geohash, quadtree or hexagons?

**Quadtree.** Start with one square. When a square contains more than, say, 100 drivers, split it into four. The centre of a city gets tiny squares, the desert a single huge one. So each cell has a similar number of drivers. The price: it is a tree in memory, and moving points cause splits and merges all the time. It is excellent for things that stand still (restaurants, charging stations).

**H3** covers the world with hexagons in 16 sizes. Uber developed it for pricing and dispatch and published it in 2018. Why six corners? In a square grid, four neighbours are at distance 1 and the four diagonal ones at distance 1.41. In a hexagonal grid, **all six neighbours are equally far** ([H3 documentation](https://h3geo.org/docs/highlights/aggregation)). So "one ring further" always means about the same distance, and rings look almost like circles.

| Resolution | Average area | Edge | 1 ring (7 cells) covers at least | 2 rings (19 cells) cover at least |
|---|---|---|---|---|
| 7 | 5.16 km² | 1.41 km | 1.4 km | 3.7 km |
| **8** | **0.74 km²** | **0.53 km** | **0.53 km** | **1.4 km** |
| 9 | 0.105 km² | 0.20 km | 0.20 km | 0.53 km |

"Covers at least" is the guaranteed radius, wherever in the middle cell the passenger stands: one edge length for one ring, 2.65 edge lengths for two (areas and edges from the [H3 table](https://h3geo.org/docs/core-library/restable); they are averages, and real cells differ by up to a factor of two in area).

Two weaknesses to know. A hexagon can't be divided exactly into smaller hexagons, so a parent cell contains its children only approximately. And a sphere can't be covered with hexagons alone: there are 12 pentagons per size, which H3 [places in the oceans](https://h3geo.org/docs/core-library/overview).

| | Geohash | Quadtree | H3 |
|---|---|---|---|
| Cell size | fixed per length; narrower towards the poles | adapts to density | fixed per resolution |
| Neighbours | 8, at different distances | 8 or more, of different sizes | 6, at one distance |
| Works with | any database with a sorted key | own memory structure | a library; the ID is a 64-bit number |
| Best for | "nearby" on an existing database | places with very uneven density | moving things, flows, statistics per area |

*Decision:* **H3 with resolution 8**, because the same cells also serve pricing and demand statistics (6.6), where equal distances matter. In a dense centre with 20 free drivers per km², one ring (5.2 km²) already contains about 100 candidates. If fewer than 10 are found, add ring after ring, up to a limit. If the interviewer prefers geohash, the design stays the same: only the function "cell and neighbours" changes.

### 6.3 150,000 updates per second

The location service keeps two maps per city: `driver → (position, cell, time, seq)` and `cell → set of drivers`. What does an update cost?

- The first map changes always: one write in memory.
- The second changes only when the driver enters another cell. At 30 km/h, a driver needs on average about 87 seconds to cross a cell of resolution 8, which is every 22nd update. So of 150,000 updates, only about **7,000 per second** touch the index.

**Partition by city.** The largest city has 60,000 drivers at peak, so 15,000 updates per second: comfortable for one node. All queries of a city go to one place, and no query must be sent to many nodes. *Alternative:* partition by hash of the cell. The load is more even, but one search asks 7 or 19 partitions. A city that outgrows one node is cut into a few large areas (H3 resolution 5, about 250 km² each). Then the border problem returns on a larger scale: near the edge, ask both nodes.

**What if the node crashes?** All positions of the city are gone, and that is almost harmless. A standby takes over with an empty map, and **four seconds later every driver has reported again**. During this time, matching waits. This is why we need no disk and no synchronous copy: *the data repairs itself faster than we could restore it*. Say this sentence in an interview.

**Details that decide in practice**

- **Expiry:** a position older than 15 s doesn't count for matching. The phone may be in a tunnel or switched off.
- **Send less:** a car that waits at the airport doesn't need 15 reports per minute. The app reports every 4 s while moving and every 30 s while standing. But then "15 seconds" must become "two missed reports", so the app tells its current rhythm. And after a failover, the new node asks all apps for one report at once. Otherwise the waiting cars stay invisible for up to 30 seconds.
- **GPS lies** between tall buildings by 50 metres and more. For the display and the arrival time, positions are moved to the most plausible road (**map matching**), using direction and previous points.
- **The live map** is needed only by the one passenger who waits: at peak, 90,000 cars are on the way to a pick-up, so 22,500 positions per second go out. "Cars near you" before the order is mere decoration: calculate it per cell and cache it for some seconds.

### 6.4 Never two trips for one driver

**What can go wrong?** Two requests find the same free driver at the same moment. Or: the driver accepts, the answer gets lost in a tunnel, and the matcher offers the driver to someone else. Or: passenger cancels and driver accepts in the same second.

Option 1: a lock with an expiry time in a cache. Fast, but a lock can expire while its holder still believes in it, and then two hold it. Option 2: one matcher per city, which decides everything alone. This avoids most conflicts, but during a failover there can be two matchers for a moment. Option 3: let the database decide with a **conditional update**.

*Decision:* 2 for efficiency **and** 3 for safety. To make an offer, the matcher claims the driver:

```sql
UPDATE drivers
SET    state = 'offered', offer_id = 'o_9', offer_until = now() + INTERVAL '15 seconds'
WHERE  driver_id = 7
  AND  (state = 'available' OR (state = 'offered' AND offer_until < now()));
-- 1 row changed: the driver is ours for 15 seconds
-- 0 rows changed: somebody was faster, take the next driver
```

Checking and changing are one step, so two matchers can't both succeed. The claim ends by itself: nobody must clean up after a crash. When the driver taps "accept", two rows must change together:

```sql
BEGIN;
UPDATE trips   SET state = 'driver_assigned', driver_id = 7
WHERE  trip_id = 't_55' AND state = 'matching';
UPDATE drivers SET state = 'on_trip', trip_id = 't_55'
WHERE  driver_id = 7 AND state = 'offered' AND offer_id = 'o_9' AND offer_until >= now();
-- commit only if BOTH statements changed exactly one row, otherwise ROLLBACK
COMMIT;
```

If the passenger cancelled a moment earlier, the first statement changes nothing, and the driver sees "the ride is gone". If the offer has expired, the second one changes nothing. There is no combination in which a trip has a driver who doesn't have the trip. This works because drivers and trips of a city are in the **same** database. If they were in two services, we would need a saga ([lesson 08](../01-fundamentals/08_consistency_cap_and_consensus.md)).

And the lost answer? The app repeats "accept" with the same `offer_id`. The service sees that this offer was already accepted by this driver, and returns the trip again.

**One offer at a time, or five in parallel?** In parallel is faster, but four drivers tap "accept" and get a refusal, which makes them angry. With one at a time, and assuming that 80 % accept, two attempts take at most 2 × (2 + 15) = 34 s and succeed in 1 − 0.2² = **96 %** of the cases. That meets our 45-second target.

### 6.5 Nearest first is not best

Two passengers, two drivers, driving times in minutes:

| | Driver 1 | Driver 2 |
|---|---|---|
| Passenger A (asked first) | **2** | 3 |
| Passenger B | 3 | 9 |

*Nearest driver at once:* A gets driver 1 (2 minutes), and B must take driver 2 (9 minutes). Together 11. *Wait two seconds and look at both:* A gets driver 2 (3), B gets driver 1 (3). Together **6**, and nobody waits long. A loses one minute, B gains six.

So the matcher collects requests for a short window, 2 seconds, and solves an **assignment problem**: connect passengers and drivers so that the sum of the costs is minimal. (The algorithm, and a measured comparison with "nearest driver first": [DSA lesson 35](../../08-dsa/35_max_flow_and_matching.ipynb), section 8.) The size is harmless. The largest city has 30 requests per second at peak, so 60 per batch. With 100 candidates each, that is 6,000 pairs, which known algorithms for minimum-cost matching (the Hungarian method and its relatives) solve in milliseconds. Ride-hailing companies describe the same idea as *batched matching*; a [survey from 2020](https://ieor.berkeley.edu/publication/dynamic-pricing-and-matching-in-ride-hailing-platforms/), by authors from Uber, reviews the strategies.

The cost is more than driving time: subtract something for a long waiting time (so that nobody starves), add something if the driver often declines this kind of trip.

**Distance is not time.** A driver 400 metres away, but on the other side of a river, may need 9 minutes. So straight-line distance is only used to pick 20 candidates. Then the **ETA service** calculates times on the road network. One trick saves nearly all the work: search *once*, backwards from the pick-up point, until all 20 cars are reached, instead of 20 searches ([shortest paths](../../08-dsa/16_shortest_paths_and_mst.ipynb)). For long routes, precomputed shortcuts in the network make the search faster by orders of magnitude. The speeds per road come from our own drivers' positions of the last minutes. On top, a model can learn the remaining error of the route planner; Uber published such a system in 2022 ([DeeprETA](https://arxiv.org/abs/2206.02127)).

### 6.6 The stadium empties

At 22:00, 20,000 people leave a stadium, and 5,000 of them request a ride within five minutes. Is that a *technical* problem? 5,000 in 300 seconds are 17 requests per second. No, it isn't. The hot spots are elsewhere:

- **The open apps:** 20,000 phones ask for cars nearby every 5 s: 4,000 queries per second for the same three or four cells. Answer from a cache per cell with a lifetime of 3 s, and almost nothing is left.
- **The drivers:** perhaps 200 are nearby. If one round takes about 35 minutes (approach through the crowd, ride, return), 200 drivers need more than **14 hours** for 5,000 rides. No server solves this.

What helps: keep requests in a fair queue and show an honest waiting time; tell drivers in the neighbouring cells early (the end of a match is known in advance); agree on pick-up zones a few streets away; offer larger cars; and **surge pricing**.

*Surge in brief:* for each cell, count open requests and free drivers over the last minutes. If demand clearly exceeds supply, raise the price by a factor: some passengers wait or walk, some drivers come. Three rules keep it bearable. Smooth the factor over neighbouring cells and over time, so that the price doesn't jump at a street corner. Fix the price in the quote. Set a maximum, and switch surge off in emergencies. That last decision is about ethics and law, not about technology, so make it a switch that an operator can use for an area at once.

### 6.7 The trip as a state machine

```mermaid
flowchart TD
    A["matching"] -->|"driver accepts"| B["driver_assigned"]
    A -->|"nobody after 5 min"| N["no_driver_found"]
    B -->|"driver cancels"| R["back to matching"]
    B -->|"driver arrives"| C["arrived"]
    C -->|"passenger gets in"| D["in_progress"]
    D -->|"destination reached"| E["completed"]
    A -->|"passenger cancels"| X["cancelled"]
    B -->|"passenger cancels"| X
    C -->|"no-show or cancel"| X
```

Every arrow is one conditional update (`WHERE state = …`) plus one row in `trip_events` plus one outbox message, in one transaction. What isn't in the picture can't happen: a `completed` trip can't be cancelled, and nobody jumps from `matching` to `in_progress`.

The driver's phone may be without a signal when the ride ends. So the app stores its events with their own time and sends them later, in order. The server accepts "completed at 14:03" at 14:20. That is why events have an `at` field, and why the fare uses it.

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the design does |
|---|---|---|---|
| a location node | a few seconds longer matching in one city | number of fresh positions per city | standby starts empty, asks all apps to report, is full within seconds |
| the matcher of a city | requests wait | age of the oldest open request | another instance takes over; conditional updates protect during the change |
| a connection server | nothing, or a short reconnect | number of connections | apps reconnect after a random pause, then ask `GET /trips/{id}` |
| the regional database | no new rides in this region; running rides continue in the app | failed transactions | failover to the synchronous standby; apps store events meanwhile |
| the ETA service | worse arrival times | error rate, latency | straight-line distance × typical city factor |
| GPS wrong in a whole district | drivers "jump", bad matches | speed above 200 km/h between two reports | ignore impossible jumps, use the last plausible point |
| five times the load on New Year's Eve | slower map | queue of position updates | first give up "cars nearby", then report every 8 s; matching and trips keep priority |

**Metrics per city, not worldwide:** time from request to accepted offer (p50, p95), share of requests without a driver, share of declined offers, *promised minus actual* arrival time, positions older than 15 s, and conflicts at the claim (0 rows). A worldwide average hides a city that has stood still for ten minutes.

**Privacy.** The history shows where people live, pray, and see a doctor. Keep precise positions for 30 days for disputes, then only coarse ones without a person. Log every access by employees. Passengers see their driver only between assignment and the end of the ride, and drivers see an exact address only after they have accepted.

## 8. Trade-offs

| Decision | Alternative | Why | When you'd switch |
|---|---|---|---|
| positions only in memory | database with a geo index | 150,000 writes/s of data that expires in seconds | few or slow objects: an ordinary database with a geo extension |
| partition by city | by cell hash | local queries, isolated failures | a city too large for one node: cut it into areas |
| H3, resolution 8 | geohash, quadtree | equal distances; also used for pricing | geohash if only a sorted index is available; quadtree for fixed places |
| batches of 2 s | nearest driver at once | lower waiting time in total | few requests per area: a batch of one gains nothing |
| conditional update in the database | lock in a cache | correct even with two matchers | never for the final decision |
| one offer at a time | several in parallel | fewer angry drivers | low acceptance rate or very few drivers |
| trips and drivers in one database | two services with a saga | one simple transaction | if teams or sizes force a split |

## Visualize it

The critical path, with a race: the passenger of trip t_55 cancels while the driver accepts.

```mermaid
sequenceDiagram
    participant P as Passenger
    participant T as Trip service
    participant M as Matcher
    participant B as Database
    participant D as Driver 7
    P->>T: request a ride
    T->>B: trip t_55, state matching
    T->>M: match t_55
    Note over M: 2 s batch, cells, driving times
    M->>B: claim driver 7 for offer o_9
    B-->>M: 1 row changed
    M->>D: offer o_9, 15 seconds
    P->>T: cancel
    T->>B: cancelled, if state is matching
    B-->>T: 1 row changed
    D->>T: accept o_9
    T->>B: assign, if state is matching
    B-->>T: 0 rows changed, roll back
    T->>B: driver 7 available again
    T-->>D: 409, the ride is gone
```

**Reading the diagram:** nobody asks "is it still free?" first and acts later. Each decision is a single conditional step in the database, and the number of changed rows is the answer. If "accept" had come first, the *cancel* would have found the state `driver_assigned`, and the rules for a late cancellation would apply.

## Common mistakes

- **Writing each position into the relational database.** 150,000 writes per second for data that nobody reads a minute later → memory for "now", a log for history.
- **Searching only the passenger's own cell.** The best driver may be across the street in the next cell → cell plus neighbours, then exact distances.
- **"Common prefix means near, different prefix means far."** Only the first half is true.
- **Reading the state, then writing it.** Between the two, somebody else does the same → conditional update, look at the number of changed rows.
- **A cache lock as the only protection.** It can expire at the wrong moment.
- **Straight-line distance as the arrival time.** Rivers, motorways, one-way streets → road network.
- **Treating the stadium as a server problem.** The scarce resource is drivers.
- **One world-wide system.** A bad release then stops all cities. Partition by region, release region by region.

## Interview corner

**Q1. What if traffic grows 100 times?**

<details><summary>Answer</summary>

15 million position updates per second and 30,000 requests per second. The partition by city still works, but large cities (1.5 million updates per second) must be split into areas, with queries across borders. Connections go to 100 million, so about 500 servers. Trip data: 240,000 transactions per second need sharding inside a region, by city. Drivers and trips of a city stay together, so the transaction at "accept" stays local. Batches get larger (6,000 requests per window in the largest city), so solve them per area instead of per city.
</details>

**Q2. Why not simply use PostgreSQL with PostGIS?**

<details><summary>Answer</summary>

For a start, it is a good choice: a small company with 1,000 drivers has 250 updates per second, and one database can answer "near" with a spatial index and handle trips as well. It ends at some thousand updates per second, since each one writes a row, an index and a log record to disk. The first step then is to move only the *positions* into memory. Trips can stay in PostgreSQL for a long time.
</details>

**Q3. A driver goes through a tunnel for two minutes, with a passenger in the car. What happens?**

<details><summary>Answer</summary>

For matching nothing: the driver is `on_trip` in the database, whatever the map says. For the display, the server marks the position as old, and the app shows the last known point or moves the car along the planned route. The phone stores its positions and sends them after the tunnel, so the fare and the history are complete. A driver without a trip who is silent for 15 s is not offered anything, but the driver's state is only set to offline after some minutes.
</details>

**Q4. How do you detect drivers who fake their position to get airport rides?**

<details><summary>Answer</summary>

Compare several signals: impossible speed between two points, positions with suspiciously constant accuracy, no movement noise, sensor data that doesn't fit, the network's IP region, and "accepted from 2 minutes away, needed 15". One signal alone is not proof. React in steps: ignore the position for matching, ask for confirmation, then a manual check. This runs asynchronously on the event log and doesn't slow down matching.
</details>

**Q5. The matcher of a city crashes after it has claimed a driver, but before the offer was sent. What now?**

<details><summary>Answer</summary>

The driver is `offered` until `offer_until`. The driver never saw anything and can't react. After 15 seconds the condition `offer_until < now()` makes the driver available again, without any cleaning job. The trip is still in state `matching`, so the new matcher finds it in the database and puts it into its next batch. The cost of the crash is some seconds.
</details>

**Q6. How do you release a new matching algorithm safely?**

<details><summary>Answer</summary>

First replay recorded requests and positions in a simulation. Then run it in the shadow of the real one: it decides, but nothing happens. Then go live in one small city. A normal A/B test by *user* is misleading here, because both groups compete for the same drivers: if group A gets better matches, group B gets worse ones. So compare the same city in alternating time slots (switchback test), or compare similar cities.
</details>

## Exercises

### Exercise 1 — electric scooters (easy)

A company has 100,000 scooters in 50 cities. A parked scooter reports every 30 s, a rented one every 5 s; 10 % are rented. How many updates per second arrive? How could you reduce them? Do you need the in-memory design of this lesson?

<details><summary>Solution</summary>

- 90,000 ÷ 30 = 3,000 and 10,000 ÷ 5 = 2,000: together **5,000 per second**.
- Parked scooters don't move. Store a position only if it has changed by more than 20 metres, and otherwise just remember "last seen" in memory. **2,000 per second** remain, and only the *end* of a rental matters for the search, a few per second.
- No. A relational database with a geo index holds 100,000 almost motionless points easily. Rented scooters aren't searched at all. "Moving and searched at the same time" is what makes ride sharing hard.
</details>

### Exercise 2 — choose a resolution (medium)

You must find **all** drivers within 500 m of any point, using H3. Compare resolution 8 with one ring and resolution 9 with two rings: is the radius guaranteed, how many cells do you look up, and how large is the searched area? Which one do you choose?

<details><summary>Solution</summary>

| | Resolution 8, 1 ring | Resolution 9, 2 rings |
|---|---|---|
| guaranteed radius | 0.53 km ✓ | 2.65 × 0.20 = 0.53 km ✓ |
| cells | 7 | 19 |
| area | 7 × 0.737 = 5.2 km² | 19 × 0.105 = 2.0 km² |

The wanted circle has 0.79 km². Coarse cells mean few lookups, but 6.6 times the wanted area, so many drivers are checked and thrown away. Fine cells mean 2.5 times the area, but 19 lookups, and drivers change their cell more often. With 20 drivers per km² it is about 100 against 40 distance calculations: nothing. **Resolution 8** is simpler. With thousands of objects per km², resolution 9 wins. (The numbers are averages. Since real cells can be smaller, take a safety margin or check with the library.)
</details>

### Exercise 3 — greedy against batch (medium)

Driving times in minutes. Requests arrive in the order A, B, C.

| | D1 | D2 | D3 |
|---|---|---|---|
| A | 3 | 4 | 10 |
| B | 3 | 8 | 12 |
| C | 5 | 6 | 7 |

Find the result of "nearest free driver at once" and the best assignment. Who gains, who loses? When would the batch be *worse* for everybody?

<details><summary>Solution</summary>

- Greedy: A–D1 (3), B–D2 (8), C–D3 (7) = **18 minutes**.
- Best: A–D2 (4), B–D1 (3), C–D3 (7) = **14 minutes**. (There are only 6 possible assignments; the others need 18, 19, 21, 21 and 23.)
- A loses one minute, B gains five.
- At night in a village, there is one request in ten minutes. A batch of two seconds always contains a single request, so the result is the same, two seconds later. Make the window depend on the number of requests in the area.
</details>

### Exercise 4 — find the bug (medium)

A colleague writes the claim like this. Explain with a timeline how one driver gets two offers, and repair it. Why does "it never happened in the tests" prove nothing?

```python
driver = db.get("SELECT state FROM drivers WHERE driver_id = 7")
if driver.state == "available":
    db.run("UPDATE drivers SET state = 'offered', offer_id = :o WHERE driver_id = 7", o=offer_id)
    send_offer(7, offer_id)
```

<details><summary>Solution</summary>

| Time | Matcher 1 | Matcher 2 |
|---|---|---|
| 0 ms | reads `available` | |
| 1 ms | | reads `available` |
| 2 ms | writes `offered`, offer o_1 | |
| 3 ms | | writes `offered`, offer o_2 |
| 4 ms | sends o_1 | sends o_2 |

Both read before either one wrote. The second update silently overwrites the first.

Repair: put the condition into the `UPDATE` (`… WHERE driver_id = 7 AND state = 'available'`), check the number of changed rows, and send the offer only if it is 1. (`SELECT … FOR UPDATE` in one transaction works as well, with a longer lock.) Add `offer_until`, too: without it, a crash after the update blocks the driver forever.

The dangerous window is about 2 ms. In a test with one user it is never hit. With 300 requests per second and few free drivers, it is hit every day. Test it on purpose, with many parallel claims for one driver: exactly one must win.
</details>

### Exercise 5 — shared rides (hard)

Now two passenger groups with similar routes may share a car, for a lower price. No passenger may lose more than 8 minutes by the detour. What changes in the data model, in the claim of a driver, and in the matching?

<details><summary>Solution</summary>

- **Data model:** a driver no longer has *one* trip but a **plan**: an ordered list of stops (pick up A, pick up B, drop A, drop B), and a number of free seats. Trips keep their own states, so A can be `in_progress` while B is still `driver_assigned`. The driver row gets a `plan_version`.
- **Claim:** "state = available" isn't enough. Use the version: `UPDATE drivers SET plan_version = 18, … WHERE driver_id = 7 AND plan_version = 17 AND free_seats >= 1`. If the plan was changed in the meantime, no row matches, and you calculate again. (This is optimistic concurrency control.)
- **Search:** candidates are now also *busy* drivers whose route passes nearby. The index therefore needs driver, seats and direction, or the cells along the remaining route.
- **Matching:** for each candidate, try the possible positions of the two new stops in the list, calculate the extra time for *all* passengers on board, and discard plans above 8 minutes. That multiplies the ETA calls. So filter first by direction, and wait longer per batch: passengers who choose the cheap option accept 30 to 60 seconds.
- **Product rules:** what happens if B cancels? A keeps the low price; the plan is calculated again.
</details>

**Further practice:** [DP-08 — Food delivery](../03-assignments/DP-08_food_delivery.md) uses the geospatial index and the claim as building blocks, and adds a third party (the kitchen) and a preparation time.

## Recap

- Separate the map (positions: huge, short-lived, in memory) from the book (trips: small, precious, transactional).
- Cells turn "near" into "equal". Always search the neighbours, too, then calculate the exact distance.
- Geohash works on any sorted index, quadtrees adapt to density, hexagons have equal distances.
- Partition by city: local queries, local transactions, local failures.
- An index of moving things refills itself after one round of reports.
- Conditional updates with an expiry time guarantee that a driver has one trip, whatever crashes.
- Matching in short batches beats "nearest first" when requests are dense. Use road time, not distance.
- In a hot region, the drivers are the bottleneck, not the servers.

## Go deeper

- [H3 documentation](https://h3geo.org/docs/) — the grid explained, with the comparison to [S2](https://h3geo.org/docs/comparisons/s2) (squares on a sphere) and other systems.
- [Redis geospatial commands: GEOADD](https://redis.io/docs/latest/commands/geoadd/) — a geohash index in a sorted set, explained in a few paragraphs.
- [Dynamic Pricing and Matching in Ride-Hailing Platforms (2020)](https://ieor.berkeley.edu/publication/dynamic-pricing-and-matching-in-ride-hailing-platforms/) — a survey of matching in batches and pricing.
- [DeeprETA: An ETA Post-processing System at Scale (2022)](https://arxiv.org/abs/2206.02127) — how a model corrects the arrival time of a route planner.
- [PostGIS documentation](https://postgis.net/documentation/) — the sensible first step for most products with "near me".
- [Explicit locking in PostgreSQL](https://www.postgresql.org/docs/current/explicit-locking.html) — what a row lock guarantees, for everyone who writes the claim.

**Next:** [lesson 11 — Payment system](11_payment_system.md).
