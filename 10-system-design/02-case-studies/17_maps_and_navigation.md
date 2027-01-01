# Maps and navigation: Google Maps — from a tile to the arrival time

**10 · System design › Case studies · Lesson 17** · ~120 min · Level: Stretch · Prerequisites: [CDN and edge](../01-fundamentals/05_cdn_and_edge.md), [batch and stream processing](../01-fundamentals/16_batch_and_stream_processing.md), [ride hailing](10_ride_sharing_and_geospatial.md), [shortest paths](../../08-dsa/16_shortest_paths_and_mst.ipynb) · updated: 2027-01-02

## What you'll learn

- Cut the world into **tiles**, count them per zoom level, and deliver them from a CDN.
- Explain why Dijkstra's algorithm is too slow from Delhi to Mumbai, and what A* and a search from both ends gain.
- Work through a **contraction hierarchy** by hand, on a map with eight junctions.
- Divide the map into cells, so that new traffic data is in use after seconds.
- Turn the positions of moving phones into speeds: **map matching**, mixing with history, and privacy.
- Calculate an arrival time and measure how good it was.
- Decide when to change the route during the trip, without sending everybody into the same side road.

## Big picture

> **Try it first.** Take 45 minutes and a blank page: "Design Google Maps: show the map, find a route, guide me there." Then read on and compare.

Think of a taxi company in the time before smartphones. It has a printed map on the wall, an old driver who knows all the good ways, and a radio on which drivers report jams. A navigation service has the same three parts:

| Part | Taxi company | Our system | How often does it change? |
|---|---|---|---|
| the picture | map on the wall | **tiles**: small square pieces of the map | daily |
| the knowledge of the ways | the old driver | a **road graph**, prepared for fast searches | weekly |
| the news | the radio | **live traffic** from phones on the road | every minute |

The three parts have very different speeds, and this is the main idea of the design. What changes rarely is calculated in advance and copied everywhere. What changes each minute must be small, and must not force us to prepare the rest again.

**About real companies.** Google has published how it predicts arrival times, and a few numbers about usage. We quote them with the year. It hasn't published which route algorithm it uses. Microsoft's Bing Maps uses a method with cells, and the open-source server OSRM offers both methods of this lesson ([survey by Bast and others, 2015](https://arxiv.org/abs/1504.05140); [OSRM documentation](https://github.com/Project-OSRM/osrm-backend/wiki/Running-OSRM)). The complete design below is our own.

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| Which parts: map, search, routes, navigation? | all four, with the weight on routes and navigation |
| How many users? | 300 million people open the map each day |
| How much driving? | 1 billion km per day with navigation (Google named [this number in 2020](https://blog.google/products/maps/google-maps-101-how-ai-helps-predict-traffic-and-determine-routes/)) |
| Which vehicles? | cars. Walking, cycling and trains come later |
| How fresh must traffic be? | a jam appears on the map after about 2 minutes |
| Where does the map come from? | open data, governments and own corrections, delivered as files |
| Must it work without a network? | yes, for areas that the user downloaded |

**Functional requirements:** move and zoom the map; find a place by name or address; get the fastest route and up to two alternatives; turn-by-turn navigation with a live arrival time; a better route if the traffic changes; offline areas.

**Non-functional requirements**

- **Fast:** a tile from the CDN within 100 ms, a route within 300 ms, also for 2,000 km.
- **Right:** a route must be drivable. A wrong turn into a one-way street is worse than a slow answer.
- **Good arrival times:** at least 90 % of the trips arrive within ±20 % of the promised time.
- **Survives a break:** a driver in a tunnel, or without network for 10 minutes, is still guided.
- **Private:** nobody, also nobody inside the company, should be able to read a person's movements from the traffic data.

**Out of scope:** Street View, satellite pictures, reviews of restaurants, advertising, making the map itself.

## 2. Estimates

One day ≈ 10⁵ s, peak = 3 × average, decimal units.

**Tiles**

| What | Calculation | Result |
|---|---|---|
| tiles per day | 300 million people × 2 openings × 20 tiles | 12 billion |
| tiles per second | 12 × 10⁹ / 10⁵ | 120,000/s, **360,000/s at peak** |
| traffic at peak | 360,000 × 30 KB | 10.8 GB/s ≈ **86 Gbit/s** |
| reaches our storage, if the CDN answers 95 % | 360,000 × 5 % | 18,000/s |

**Routes**

| What | Calculation | Result |
|---|---|---|
| trips per day | 1 billion km / 10 km | 100 million |
| route requests by people | 3 per trip (also people who only look) | 300 million/day, 3,000/s, 9,000/s at peak |
| hours on the road | 1 billion km / 40 km/h | 25 million hours per day |
| phones that navigate at the same time | 25 million × 3,600 s / 10⁵ s | 900,000, **2.7 million at peak** |
| "is there a better route now?" | each phone every 2 minutes: 2.7 million / 120 | 22,500/s at peak |
| all route searches | 9,000 + 22,500 | **31,500/s at peak** |

**Positions**

| What | Calculation | Result |
|---|---|---|
| points per second | one per second and phone | 2.7 million/s at peak |
| requests per second | 10 points in one message | 270,000/s |
| bytes | 2.7 million × 20 bytes | 54 MB/s at peak |
| per day | 25 million h × 3,600 × 20 bytes | 1.8 TB |

**The road graph.** The road network of Western Europe that researchers use for measurements has 18 million junctions and 42.5 million directed roads, and takes 0.4 GiB in memory ([survey](https://arxiv.org/abs/1504.05140), table 1). We assume 15 times as much for the world: 270 million junctions, 640 million directed roads, about 6 GB. With names, turn rules and prepared data perhaps 50 to 100 GB.

**What the numbers decide**

- **The map picture is a CDN problem.** 86 Gbit/s of files that are the same for everybody. Our own servers hardly notice it.
- **The road graph fits into the memory of one server.** So we don't split it over many machines. Each route server has the complete graph of its continent, and we add servers for more requests.
- **The route algorithm decides the cost.** At 31,500 searches per second, a method that needs 2 seconds would keep about 69,000 processor cores busy. One with 2 milliseconds needs 63. Section 6.3 shows both.
- **Most route searches come from phones that are already on the way,** not from people who type an address. So the check for a better route must be cheap.
- **Positions are a stream,** useful for minutes. We keep speeds, not points.

## 3. API

```text
GET  /tiles/{area_version}/{z}/{x}/{y}.mvt        → a piece of the map (from the CDN, kept for a year)
GET  /traffic/{z}/{x}/{y}                         → colours for road numbers (kept for 60 s)
GET  /v1/places?q=india+gate&near=28.61,77.21     → list of places with coordinates
POST /v1/routes                                   → up to 3 routes
POST /v1/trips/{trip_token}/points                → positions; the answer can contain a new route
GET  /v1/offline/{region}?have={version}          → file with map, places and roads, or only the difference
```

A route request and its answer, shortened:

```json
{"from": [28.6129, 77.2295], "to": [28.5562, 77.1000], "heading": 180, "depart": "now", "avoid": ["tolls"]}

{"graph_version": "2027-01-01", "traffic_time": "2027-01-02T08:31:00Z",
 "routes": [{"seconds": 2040, "metres": 18200, "shape": "encoded line…", "roads": [880123, 880124],
             "steps": [{"at": 0, "text": "Go south on Rafi Marg"}]}]}
```

- **`heading`** is the direction of travel. A car on a motorway can't start in the other direction, so the position alone isn't enough.
- **`roads`** is the list of road numbers. The server uses it later to recalculate the time of *this* route, which is much cheaper than a new search.
- **`traffic_time`** tells the phone how old the traffic data is. The app can say "without live traffic" if it's too old.
- **`trip_token`** is a random number for one trip. It isn't connected with the account (section 6.6).

## 4. Data model

| Data | Where | Size | Changes | Why there |
|---|---|---|---|---|
| map objects (roads, rivers, houses) | database with a geo index, only for the build | some TB | all the time | source for everything; no user request touches it |
| tiles | object storage + CDN | about 100 GB to some TB | daily, by area | many readers, same bytes |
| places | search index, split by region | 200 million × 1 KB = 200 GB | minutes to hours | text search plus position |
| road graph with cells | file, loaded into the memory of the route servers | 50–100 GB for the world | weekly build | random access, billions of steps per second |
| usual speeds | file, in memory | a few GB (see below) | weekly | for each road and time of the week |
| live speeds | key-value store in memory, sent to the route servers | 640 million roads × 4 bytes = 2.6 GB at most | every minute | small and short-lived |
| positions of phones | stream, deleted after 24 hours | 1.8 TB per day | constantly | only raw material |

**Usual speeds** deserve a second look. A speed for each quarter of an hour in the week means 7 × 96 = 672 values per road. With one byte each, 640 million roads need 430 GB. But most roads behave alike: fast at night, slow at 8 and at 18 o'clock. So we store a few thousand typical curves, and per road only the free speed (1 byte) and the number of its curve (2 bytes). That is 640 million × 3 bytes ≈ **2 GB**.

## 5. High-level design

There are two halves. The first one is a factory that runs without users:

```mermaid
flowchart LR
    S["Sources<br/>open data, governments,<br/>corrections"] --> B["Map build<br/>check, merge"]
    B --> T["Tile maker"]
    B --> P["Place index<br/>maker"]
    B --> G["Graph maker<br/>junctions, cells"]
    T --> O[("Object storage")]
    O --> C["CDN"]
    P --> I[("Search index")]
    G --> Q["Test: 100,000<br/>known routes"]
    Q -->|"only if fine"| R["Route servers<br/>graph in memory"]
```

*Reading the diagram:* one source becomes three products. Each product has its own version and can be built again without the others. The test before the route servers is important. One wrongly deleted bridge can send thousands of cars on a detour of 40 km, and no server would report an error.

The second half answers the users:

```mermaid
flowchart LR
    U["Phone"] -->|"1 · tiles"| C["CDN"]
    U -->|"2 · place"| F["Place search"]
    U -->|"3 · route"| A["Route service<br/>graph in memory"]
    U -->|"4 · points"| K[("Stream")]
    K --> M["Map matching<br/>point → road"]
    M --> V["Speeds<br/>per road, 1 min"]
    V -->|"5 · new times"| A
    H[("Usual speeds")] --> V
    A --> E["Arrival time<br/>model"]
    V --> E
```

**The read path, a user opens the app and wants to go to the airport:**

1. The phone calculates which tiles the screen needs and gets them from its own cache or the CDN.
2. The place search finds "airport" and returns coordinates.
3. The route service snaps both positions to roads, finds the best routes in its memory, and asks the arrival time model for the time of each.
4. The phone gets the routes with all instructions, and the map along the way. From now on it can guide the driver alone.

**The write path, the same phone on the road:**

1. It collects one point per second and sends ten of them together.
2. Map matching decides on which road the points lie, and calculates the speed.
3. Each minute, the speeds of all phones on a road become one travel time. It is mixed with the usual speed.
4. The route servers get the changed times and use them for the next search.

So each driver is a customer and a sensor. This is a circle: good routes bring users, users bring traffic data, and the data makes the routes better. A new competitor has the same algorithms, but not the phones.

## 6. Deep dives

### 6.1 Tiles: cut the world into squares

Nobody can send the map of the world to a phone. So we cut it. On **zoom level** 0 the whole world is one square tile. On each next level every tile is divided into four. So level *z* has 2^z × 2^z = 4^z tiles:

| Level | Tiles | Width of a tile at the equator | You see |
|---:|---:|---:|---|
| 0 | 1 | 40,075 km | the world |
| 5 | 1,024 | 1,252 km | a large country |
| 10 | 1 million | 39 km | a city |
| 15 | 1.07 billion | 1.2 km | streets |
| 20 | 1.1 trillion | 38 m | houses |

A tile has three numbers as its name: z, x and y. The phone calculates them from the position, without asking a server. This naming is used by most web maps, for example by [Google](https://developers.google.com/maps/documentation/tile/roadmap) (levels 0 to 22) and [OpenStreetMap](https://wiki.openstreetmap.org/wiki/Slippy_map_tilenames):

```python
import math

def tile_of(lat, lon, zoom):
    n = 2 ** zoom                                   # columns = rows
    x = int((lon + 180) / 360 * n)
    y = int((1 - math.asinh(math.tan(math.radians(lat))) / math.pi) / 2 * n)
    return x, y

for zoom in [0, 5, 10, 15]:
    print(zoom, tile_of(28.6129, 77.2295, zoom), "of", 4 ** zoom)
```

```text
0 (0, 0) of 1
5 (22, 13) of 1024
10 (731, 427) of 1048576
15 (23413, 13664) of 1073741824
```

India Gate in Delhi lies in all four. Divide x and y by 2 and round down, and you get the tile one level above. So while the new tile is loading, the phone shows an enlarged quarter of the old one.

**Picture or data?** There are two kinds of tiles:

| | Raster tile | Vector tile |
|---|---|---|
| Contains | a finished picture, often 256 × 256 pixels | lines, areas and names as coordinates |
| Who draws? | the server, once | the phone, 60 times per second |
| Turn the map, tilt it, dark mode, other language | a new set of pictures for each | the same tile, drawn differently |
| Between two levels | blurred | sharp |
| Levels to store | all, up to 20 | up to about 15; the phone enlarges further |
| Needs | any browser | a graphics chip and more program code |

Count the storage for pictures. All levels from 0 to 20 together are 1.47 trillion tiles. At 15 KB each that is **22 PB** for one language and one colour style. Most of them show water or desert, so a clever server would store these only once and draw rare tiles on demand. Still, vector tiles are far smaller. A complete vector map of the world for the levels 0 to 15, made from OpenStreetMap, has about **120 GB** ([Protomaps](https://docs.protomaps.com/basemaps/downloads), January 2027). It fits on a phone with a large memory. We take vector tiles, and keep raster tiles only for satellite pictures.

**Each level shows different things.** On level 5 you want borders and large cities, not every footpath. So the tile maker chooses for each level what is shown, and simplifies the lines. A coast with 100,000 points becomes one with 300. Without this step, the tile of level 0 would contain the complete world in full detail.

**Updating without confusion.** A tile lives in many caches: phone, CDN, browser. We never change a tile in place. The address contains a version, and a new version is a new address. But if one version counted for the whole world, each nightly build would empty all caches. So each of the 1,024 areas of level 5 has its own version number. At the start the app loads this small list, a few kilobytes. If only a street in Pune has changed, only the tiles in that area get new addresses.

**The traffic colours are not in the tiles.** They change each minute, and the map under them doesn't. So they're a second, tiny layer: "road 880123: red". The phone paints the road that it already has.

### 6.2 Finding a place

The general methods are in [search systems](../01-fundamentals/17_search_systems.md) and [autocomplete](08_search_autocomplete.md). Three things are special for maps:

- **The position is part of the question.** "Pharmacy" means: near me. So the index is divided by region, and each place also has the numbers of its cells ([geohash and hexagons](10_ride_sharing_and_geospatial.md), sections 6.1 and 6.2 there). The search looks into the own cell and its neighbours first. The order then depends on text, distance, and how well known the place is.
- **Some names must be found from everywhere.** Somebody in Delhi who types "Eiffel Tower" doesn't want a hotel of that name next door. A small worldwide index with famous places is asked at the same time, and the results are merged.
- **An address is not a place.** Turning "12 Park Street" into coordinates is called **geocoding**. If house number 12 isn't in the data, but 8 and 20 are, we take a point on the line between them. The other direction, from a point to an address, is **reverse geocoding**: which areas contain this point, and which road is next to it?

The result should be the *entrance* for cars, not the middle of the area. At an airport these can be 5 km apart, and a perfect route to the wrong point is a wrong route.

### 6.3 Why the simple route search is too slow

For a computer, the road network is a **graph**: each junction is a node, each piece of road is an edge with a weight. The weight is the travel time in seconds. One-way streets are edges in one direction only. "No left turn" is a rule for a pair of roads, so real systems also store costs for turns.

**Dijkstra's algorithm** visits the junctions in the order of their travel time from the start, until it reaches the goal ([DSA lesson 16](../../08-dsa/16_shortest_paths_and_mst.ipynb)). Delhi to Mumbai is about 1,400 km. Before the algorithm can visit Mumbai, it must visit everything that is *nearer* to Delhi: each village street in the Himalayas, all of Punjab, large parts of Nepal. It has no idea of direction, and it doesn't know that a village street isn't useful for a long trip.

Two improvements are easy:

- **Search from both ends.** One search goes forward from Delhi, one backward from Mumbai. Two circles with half the radius have together half the area of the large one: 2 × (½)² = ½. So we save about half.
- **A\***. Add a lower limit of the time that is still needed, for example the straight line at the highest allowed speed. Then the search prefers junctions in the direction of the goal. Roads are much slower than this limit, so in practice the gain is not large either.

Measured on the road network of Western Europe (18 million junctions, random pairs of start and goal, one processor core; [survey, table 1](https://arxiv.org/abs/1504.05140)), and multiplied with our 31,500 searches per second:

| Method | Visited junctions | Time per search | Cores for 31,500/s |
|---|---:|---:|---:|
| Dijkstra | 9.3 million | 2.2 s | 69,000 |
| Dijkstra from both ends | 4.9 million | 1.2 s | 38,000 |
| cells (CRP, section 6.5) | 2,766 | 1.65 ms | 52 |
| contraction hierarchy (section 6.4) | 280 | 0.11 ms | 3.5 |

Most real trips are short, so Dijkstra would do better than in this table. But a service can't say: "Please, only short trips." And real requests need more than the pure search: alternatives, unpacking, instructions. If we plan 10 ms for everything, we need 315 busy cores, so about 20 servers with 32 cores at half load. With copies in three regions of the world, 60 servers. Routes for a billion kilometres per day are cheap, *if* the map is prepared.

### 6.4 Contraction hierarchies, by hand

How does a human plan a long trip? Small streets to the next large road, large road to the motorway, motorway to Mumbai, and then down again. A human ignores nearly all small streets on the way. A **contraction hierarchy** (CH) gives the computer this knowledge, but without trusting road signs. It calculates from the travel times which junctions are important ([Geisberger, 2008](https://ae.iti.kit.edu/download/diploma_thesis_geisberger.pdf)).

We do it on a map with eight junctions. Times are in minutes, all roads can be used in both directions:

```mermaid
flowchart LR
    A((A)) ---|7| B((B))
    B ---|4| C((C))
    C ---|3| D((D))
    A ---|3| E((E))
    E ---|2| F((F))
    B ---|1| F
    F ---|7| G((G))
    C ---|3| G
    G ---|7| H((H))
    D ---|2| H
```

**Preparation.** We remove the junctions one after the other, the least important first. Each time we ask for every pair of neighbours of the removed junction: *was the way through it the only fastest way between them?* If yes, we add a **shortcut** with the same time. If another way is as fast or faster, that other way is a **witness**, and we add nothing.

Which one goes first? A good rule is the **edge difference**: shortcuts that we'd have to add, minus roads that disappear.

| Junction | A | B | C | D | E | F | G | H |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| needed shortcuts | 0 | 2 | 3 | 1 | 1 | 2 | 0 | 0 |
| roads that disappear | 2 | 3 | 3 | 2 | 2 | 3 | 3 | 2 |
| difference | −2 | −1 | 0 | −1 | −1 | −1 | **−3** | −2 |

G has the smallest number, so nobody needs it for a fast way. C has the largest: many fast ways go through it. G goes first. Then the values of the others are calculated again, and a junction whose neighbours are already gone waits a little. In this way we get the order **G, A, D, F, H, B, E, C**. Check each step on paper:

| Step | Remove | Neighbours that are left | Pairs, and the best other way | Add |
|---:|---|---|---|---|
| 1 | G | C 3, F 7, H 7 | C–F: 10, but C–B–F = 5. C–H: 10, but C–D–H = 5. F–H: 14, but F–B–C–D–H = 10 | nothing |
| 2 | A | B 7, E 3 | B–E: 10, but B–F–E = 3 | nothing |
| 3 | D | C 3, H 2 | C–H: 5, no other way is left | **C–H = 5** (through D) |
| 4 | F | B 1, E 2 | B–E: 3, no other way is left | **B–E = 3** (through F) |
| 5 | H | C 5 | only one neighbour, no pair | nothing |
| 6 | B | C 4, E 3 | C–E: 7, no other way is left | **C–E = 7** (through B) |
| 7 | E | C 7 | only one neighbour | nothing |
| 8 | C | none | | nothing |

After each step, all travel times between the remaining junctions are still right. That is the whole trick: either a witness or a shortcut replaces what we took away.

Look at step 6. The shortcut C–E contains the connection B–E, and this is itself a shortcut. Shortcuts can contain shortcuts, so one of them can stand for hundreds of kilometres of motorway.

**What do we store?** For each junction, its neighbours at the moment of its removal (the third column). All of them were removed later, so they're more important. We call these connections **upward**.

**The query, from A to H.** Two searches start, one at A and one at H. Both may only go upward:

```mermaid
flowchart BT
    A(["A · start"]) -->|3| E((E))
    A -->|7| B((B))
    B -->|"3 (shortcut)"| E
    B -->|4| C(["C · top"])
    E -->|"7 (shortcut)"| C
    H(["H · goal"]) -->|"5 (shortcut)"| C
```

| Search | Visits | Finds |
|---|---|---|
| from A | A (0) | E = 3, B = 7 |
| from H | H (0) | C = 5 |
| from A | E (3) | C = 3 + 7 = 10 |
| from H | C (5) | C is known from both sides: 10 + 5 = **15** |
| from A | B (7) | C = 11 and E = 10, both worse |
| from A | C (10) | nothing above it, finished |

The fastest time is 15 minutes: A → E → C → H.

**Unpacking.** The driver needs real roads. C–E goes through B, and B–E goes through F. C–H goes through D:

```text
A – E – C – H
A – E – (B) – C – (D) – H            open C–E and C–H
A – E – (F) – B – C – D – H          open B–E
3 + 2 + 1 + 4 + 3 + 2 = 15 minutes
```

Compare: the direct-looking way A–B–C–D–H takes 7 + 4 + 3 + 2 = 16.

**Why can't the upward searches miss the best route?** Take any fastest route and look at its least important junction that has a more important neighbour on both sides, so a "valley". When this junction was removed, its two neighbours were still there, and a shortcut or a witness with the same time replaced the way through it. So there is an equally fast way without this valley. Repeat this until no valley is left. What remains goes up, reaches one top, and goes down. Our two searches find exactly such ways.

**On large maps.** In the [lab](17_maps_and_navigation_lab.ipynb) you build this for 3,600 junctions. Dijkstra visits 1,857 junctions on average, and the hierarchy 68. When the map grows by a factor of 25, Dijkstra needs 25 times the work, and the hierarchy only 3.5 times. For Western Europe the preparation takes about 5 minutes on one machine, and a query visits 280 junctions of 18 million.

### 6.5 Traffic changes each minute: cells

The shortcut C–E = 7 contains three road times that were added up in advance. Now there's an accident between F and B, and this road takes 20 minutes instead of 1. The shortcut still says 7. The answer is wrong, and there is no error message.

Could we repeat the preparation? The survey measured the preparation on 12 cores (table 2): 2 minutes for simple travel times, and with costs for turns, as in reality, 23 to 29 minutes. That's too slow for news that should be used within two minutes. Also, the method depends on the kind of weights. For the shortest *distance* instead of the shortest time, a query took eight times as long in the same test, because motorways are then no longer special.

The second method separates what is stable from what changes. It is known as **customizable route planning** (CRP):

- The **roads** change rarely. Dividing them into cells can take long.
- The **times** change each minute. Using new times must be fast.

**Step 1, rarely: divide the map into cells.** Each cell has, for example, some thousand junctions, and the borders are drawn where few roads cross them: along rivers, railways, around cities. Junctions with a road into another cell are **border junctions**.

**Step 2, with each new set of times: one small table per cell.** It contains the fastest time from each border junction to each other one, inside the cell.

**Step 3, the query.** In the cells of start and goal the search uses real roads. All cells between them are crossed with the table, in one jump.

```mermaid
flowchart LR
    subgraph S["cell of the start: real roads"]
        s((start)) --- a((·)) --- p1((border))
        s --- b((·)) --- p1
    end
    subgraph M["cell between: only the table"]
        P((P)) ---|9| R((R))
        P ---|6| Q((Q))
        Q ---|5| R
    end
    subgraph T["cell of the goal: real roads"]
        r1((border)) --- c((·)) --- t((goal))
        r1 --- d((·)) --- t
    end
    p1 ---|2| P
    R ---|3| r1
```

**An example for step 2.** The middle cell has the border junctions P, Q and R, and two inner junctions x and y. The roads are P–x 2, x–Q 4, x–y 3, y–R 4 and Q–R 5. The table is:

| | Calculation | Normal | Jam: x–y takes 8 |
|---|---|---:|---:|
| P–Q | P–x–Q = 2 + 4 | 6 | 6 |
| Q–R | direct | 5 | 5 |
| P–R | P–x–y–R = 2 + 3 + 4 | 9 | **11** (now P–x–Q–R = 2 + 4 + 5) |

The jam changes one number in one table. All other cells stay as they are. In reality there are several levels: small cells form larger cells, and for the larger ones the tables of the small ones are used. So a jam in Pune changes one small cell and the few larger ones that contain it.

**How fast is this?** For all of Western Europe, calculating *all* tables with new times took 0.37 s on 12 cores. A query took 1.7 ms, with or without turn costs (survey, table 2). So compared with the hierarchy we pay 15 times as much per query (1.65 instead of 0.11 ms), and new traffic is in use after a second instead of half an hour.

| | Contraction hierarchy | Cells |
|---|---|---|
| Query, Western Europe | 0.11 ms | 1.65 ms |
| New travel times | minutes | below 1 s |
| Turn costs, other profiles ("no tolls", lorry) | slower, a preparation for each | nearly the same, one set of tables for each |
| Good for | fixed times, huge tables of distances | live traffic |

The open-source server OSRM gives its users the same advice: cells ("multi-level Dijkstra") for regular traffic updates, contraction hierarchies for very large distance tables ([documentation](https://github.com/Project-OSRM/osrm-backend/wiki/Running-OSRM)).

**Our decision: cells.** Each route server has the graph with its cells in memory. Once per minute it gets the list of changed road times, calculates the tables of the affected cells in the background, and then switches to the new set at once. A running query finishes with the old set. So no query sees half of the new times.

### 6.6 From phones to speeds

**Step 1: which road is it?** GPS in a city is wrong by 5 to 20 metres, more between high houses. A motorway and its side road can be 25 metres apart, and one can be jammed while the other is free. If we take the nearest road for each point, the car seems to jump between them.

**Map matching** looks at the whole chain of points. A good chain of roads must fit in two ways: each point is near its road, and a car can really drive from one road to the next in this time. A well-known solution comes from [Newson and Krumm (2009)](https://www.ismll.uni-hildesheim.de/lehre/semSpatial-10s/script/6.pdf). It uses a **hidden Markov model**: we see the points, and the roads are the hidden truth that we want to guess.

A small example: the motorway **M** lies at 0 m, the side road **S** at 25 m. The points are at 3, 14 and 2 m across. We give each point the cost (distance / 10)² / 2, and each change of the road costs 6, because there is no exit here:

| Point at | Cost if on M | Cost if on S | Nearest road |
|---:|---:|---:|---|
| 3 m | 0.045 | 2.42 | M |
| 14 m | 0.98 | 0.605 | **S** |
| 2 m | 0.02 | 2.645 | M |

| Chain | Cost |
|---|---:|
| M, M, M | 0.045 + 0.98 + 0.02 = **1.05** |
| M, S, M (always the nearest) | 0.045 + 6 + 0.605 + 6 + 0.02 = 12.67 |
| S, S, S | 2.42 + 0.605 + 2.645 = 5.67 |

The car stayed on the motorway. With many points you don't try all chains. For each point and each road you keep only the cheapest chain that ends there (the **Viterbi algorithm**, exercise 4 of the lab). The work is then the number of points times the few roads nearby.

**Step 2: the speed.** Two matched points, 10 seconds apart and 140 m apart *along the road*, mean 14 m/s ≈ 50 km/h. Some phones must not count: people walking, buses at a stop, motorbikes between the queues, a car that is parked.

**Step 3: many phones, one value.** The stream is partitioned by road number. For each road and minute we take the **median**, so one strange phone changes nothing ([batch and stream processing](../01-fundamentals/16_batch_and_stream_processing.md) explains windows and late events). But what if only three phones came by? Then we mix live data with the usual value. The more phones, the more weight for the live data:

```python
def travel_time(usual_kmh, live_kmh, phones, trust=5):
    """Seconds per km. Mixes times, not speeds, because times are what we add up along a route."""
    usual, live = 3600 / usual_kmh, 3600 / live_kmh
    weight = phones / (phones + trust)
    return usual + weight * (live - usual)

for phones in [0, 3, 20, 200]:
    seconds = travel_time(usual_kmh=50, live_kmh=18, phones=phones)
    print(f"{phones:>3} phones: {seconds:5.1f} s per km = {3600 / seconds:.1f} km/h")
```

```text
  0 phones:  72.0 s per km = 50.0 km/h
  3 phones: 120.0 s per km = 30.0 km/h
 20 phones: 174.4 s per km = 20.6 km/h
200 phones: 196.9 s per km = 18.3 km/h
```

*What just happened:* without phones we believe the history. With three, we become careful. With 200, the history hardly counts. So a street without any users still has a sensible value, and no jam appears because of one slow tractor.

**Step 4: privacy.** A chain of positions is very personal: it starts at somebody's home and ends at their doctor. Google says that it uses [aggregated location data](https://blog.google/products/maps/google-maps-101-how-ai-helps-predict-traffic-and-determine-routes/) for traffic, but we found no exact description of the method. In our design:

- **A random number per trip,** not the account. Two trips of the same person can't be connected.
- **The first and last 500 metres are not sent.** They would show the home and the destination. They're also the least useful part for traffic.
- **A minimum number.** Live speeds are published only if at least 3 different trips were on the road in the window. Otherwise the usual value is used.
- **Short life.** Raw points are deleted after 24 hours. Only speeds per road remain.
- **The personal history stays with the person.** Google went this way too: in December 2023 it [announced](https://blog.google/products/maps/updates-to-location-history-and-new-controls-coming-soon-to-maps/) that the Timeline is stored on the user's device, not on its servers.

Be honest in the interview: removing the name alone doesn't make a chain of positions anonymous. Few people drive from *this* house to *that* office. So it's the combination of cutting, minimum numbers and deletion that protects.

### 6.7 The arrival time

The simplest arrival time (**ETA**, *estimated time of arrival*) is the sum of the current travel times of all roads on the route. It has a mistake that grows with the length of the trip: **you aren't on all roads now.**

Example: 60 km of motorway, 100 km/h. At the moment there's a jam from kilometre 45 to 55, where cars drive 20 km/h. It is 9:00, and this jam usually ends at 9:15.

| Method | Calculation | Arrival time |
|---|---|---:|
| all roads as they are **now** | 50 km at 100 + 10 km at 20 = 30 + 30 min | 60 min |
| each road as it will be **when you get there** | you reach km 45 at 9:27; the jam dissolves, 60 km/h: 30 + 10 min | 40 min |

So we need a *prediction* for each road: what will the speed be in 5, 15, 30, 60 minutes? For the next minutes, the current value is best. For two hours later, the usual value of that hour is best. Between them we mix. A model that has learned from past days does this better than a fixed formula, because it also knows that a jam on one road soon reaches the road behind it.

Google described its model in 2020. It joins neighbouring roads to **supersegments**, and a graph neural network predicts the travel time for each of them, for several points in the future ([DeepMind, 2020](https://deepmind.google/blog/traffic-prediction-with-advanced-graph-neural-networks/); [the paper, 2021](https://arxiv.org/abs/2108.11482)). Before that, by Google's own account, the time was already right for over 97 % of the trips. The new model reduced the remaining bad cases, by more than 40 % in cities like Sydney.

**Search with a simple number, answer with the good one.** The model is too slow for each road in a search. So the search uses the simple times from section 6.5 and returns perhaps three candidates. Only for these we ask the model. This is the same pattern as in a [feed](04_news_feed.md): a cheap first step finds candidates, and an expensive second step puts them in order.

**How good was it?** After each trip we know the truth, so each trip is a free test. Five trips:

| Trip | Promised | Real | Difference |
|---|---:|---:|---:|
| 1 | 22 min | 24 | +2 |
| 2 | 35 | 34 | −1 |
| 3 | 12 | 12 | 0 |
| 4 | 48 | **66** | +18 |
| 5 | 18 | 19 | +1 |

- **Average of the differences:** +4 min. On average we promise too little. But the average comes from one trip.
- **Median of the absolute differences:** 1 min. Looks great, and hides trip 4.
- **Share within ±20 %:** 4 of 5. Trip 4 took 66 minutes instead of 48, which is 38 % more than promised.

Trip 4 is the person who misses the train. So measure the **share of bad promises**, not only an average, and separately by city, time of day and length of the trip. Note also that the two directions aren't equal: 10 minutes early is pleasant, 10 minutes late isn't.

### 6.8 On the way: when do we change the route?

The phone has the complete route. It compares each position with it, without the server. There are two reasons for a new route.

**1. The driver left the route.** One point beside the road may be a GPS error. So the phone waits until about three points in a row fit better on another road. Then it asks for a new route, with position *and heading*. Also, the next possible turn must be far enough away: at 100 km/h a car makes 28 m per second. If the answer takes 2 seconds and the driver needs 5 to react, turns in the next 200 m are useless.

**2. A better route exists.** Every two minutes the phone asks. The server first adds up the current times for the rest of the old route (cheap, because the phone sends the list of roads), then searches for a better one. It proposes a change only if the gain is clear, for example at least 2 minutes *and* 5 % of the remaining time. Without this limit, the app would jump between two routes that are nearly equal, and nobody trusts a guide who changes their mind each minute.

**The problem of the good advice.** A navigation app with many users isn't only watching the traffic, it *makes* traffic. Let's calculate. After an accident, a motorway lets only 2,000 cars per hour pass. 3,600 arrive per hour. Next to it is a side road that can take 600 more. 60 % of the drivers use our app:

| Advice | Side road gets | Motorway gets | Result after one hour |
|---|---:|---:|---|
| nobody changes | 0 | 3,600 | 1,600 cars wait on the motorway |
| **all app users** change (2,160) | 2,160 | 1,440 | 1,560 cars wait in the village; the motorway has free space |
| only as many as fit (600) | 600 | 3,000 | 1,000 cars wait on the motorway, the side road flows |

In the second case the system makes a new jam, sees it two minutes later, and sends all back. The traffic swings from one road to the other. So:

- **Count your own advice.** The server knows how many cars it has just sent to the side road, before they arrive there. It adds the expected delay to the time of this road.
- **Divide.** Among routes that are nearly equal, choose by chance, with weights.
- **Know the limits of roads.** A street in front of a school isn't a detour for 2,000 cars, even if it's empty now. Cities can give such rules, and they belong into the graph as costs.

### 6.9 Offline maps

A driver downloads an area before a holiday. The package contains four things that we have already: vector tiles, a small place index, the road graph, and the *usual* speeds.

How large is this? An area of 50 × 50 km around Delhi: a tile of level 14 is there 2.15 km wide, so we need about 540 of them. All levels above add one third, together about 720 tiles. At 30 KB, that is **22 MB**, plus roads and places. The levels below 14 aren't needed, because the phone enlarges vector tiles.

Routes are calculated on the phone. For an area of this size even Dijkstra or A* is fast enough, and the cells of section 6.5 work too. What's missing is the news. Google's offline maps show the same limits: no traffic information and no alternative routes, and the whole route must lie inside the area ([Google Maps help](https://support.google.com/maps/answer/6291838?hl=en), January 2027).

- **Updates:** send only what changed since the version on the phone.
- **Expiry:** an old map is dangerous, because roads change. So a package has an end date, and the app renews it in Wi-Fi before that.
- **The same code for every trip.** During an online trip the phone also keeps the tiles and roads along the route, some kilometres to both sides. In a tunnel it estimates the position from the last speed, and after a wrong turn without network it finds the way back alone.

## 7. Failure modes and operations

| What fails | What users notice | What the system does | What you watch |
|---|---|---|---|
| traffic stream stands still | nothing at first, and that's the danger | after 5 minutes route servers move step by step to the usual speeds; the app says "without live traffic" | age of the newest speed, per region |
| a route server dies | nothing | another one has the same graph; a new one needs minutes to load 50–100 GB, so keep spare ones | free capacity, loading time |
| a wrong map build | strange detours | test routes before the release, then 1 % of the servers, then all; the old file is still there | length of routes compared with yesterday |
| a region of our cloud fails | slower answers | phones go to the next region; all data there is a copy ([several regions](../01-fundamentals/20_multi_region_systems.md)) | round trips, load after a failover |
| CDN problem | grey squares | the phone shows enlarged tiles of other levels; the route line is still drawn | share of failed tiles, by country |
| somebody fakes a jam | empty street in red | minimum number of trips, comparison with the history, limits per device (exercise 3) | roads that change without a pattern |
| phone without network | no new traffic | the route and the area around it are on the phone | length of the breaks |

**A dangerous silence.** Most failures here don't produce errors. A route over a closed bridge has status 200. So besides the error rate, you need checks of the content: the average route length per city, the share of drivers who leave the proposed route, and the share of bad arrival times. If 30 % of the drivers leave the route at the same junction, the map is probably wrong there. This is also the cheapest way to find errors in the map.

**Load is predictable.** It has two peaks on working days, and large ones at the start of holidays. New servers load a large file first, so scale before the peak, by the clock, not when the processors are already busy.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| vector tiles | raster tiles | small, sharp, one set for all languages | satellite pictures; very simple devices |
| versions per area in the address | short cache time | tiles can stay in caches for a year | small map that is rebuilt completely |
| complete graph in each route server | graph split over machines | a search never leaves the memory of one machine | graph larger than a server |
| cells (CRP) | contraction hierarchy | new travel times in below a second | fixed times, or millions of distances at once |
| simple times for the search, model for 3 candidates | model everywhere | speed | model becomes as cheap as a table |
| positions every 10 s in one message | one message per second | a tenth of the requests, saves battery | showing a moving car to others ([ride hailing](10_ride_sharing_and_geospatial.md)) |
| delete raw points after 24 h | keep them for later research | protects people, and it's cheaper | only with consent, in a separate system |
| phone guides alone, server advises | server guides step by step | works in tunnels | never for driving |

## Visualize it

One trip, with a jam on the way:

```mermaid
sequenceDiagram
    participant P as Phone
    participant R as Route service
    participant T as Traffic (stream)
    P->>R: route to the airport, heading south
    R-->>P: 3 routes, best one 34 min
    Note over P: guides alone from here
    loop every 10 seconds
        P->>T: 10 points, random trip number
    end
    Note over T: accident, speeds on road 880130 fall
    T->>R: new time for road 880130
    Note over R: recalculates 1 cell and its parents
    P->>R: still the best? (every 2 min)
    R-->>P: old route now 41 min, other one 36
    Note over P: gain 5 min: ask the driver
```

*Reading the diagram:* the phone never waits for the server while driving. The traffic data comes from *other* phones that are already in the jam. The phone in the picture has sent its own points too, and helps the drivers behind it in the same way.

The pictures of the four search methods, with all visited junctions as dots on a map, are in the [lab](17_maps_and_navigation_lab.ipynb).

## Common mistakes

- **"I use Dijkstra" and nothing more.** It is right and takes seconds on a continent. → Say what you prepare in advance, and what it costs.
- **Contraction hierarchies with live traffic, without a word about the preparation.** → Shortcuts contain old times. Explain cells, or how often you rebuild.
- **Splitting the road graph over 100 servers, because "maps are big data".** Each search would jump between machines. → The graph fits into memory. Copy it.
- **Traffic colours inside the map tiles.** All caches are worthless after a minute. → A separate small layer.
- **The nearest road for each GPS point.** → Match the whole chain.
- **Averaging speeds.** 1 km at 100 km/h and 1 km at 20 km/h take 36 + 180 s, which is 33 km/h and not 60. → Add up times.
- **The sum of the current times as the arrival time of a long trip.** → Use the time at which you'll be there.
- **The fastest route for each driver, without thinking about all others.** → Count your own advice.
- **Keeping all positions "because they may be useful".** → They're the most sensitive data of the company. Keep speeds.

## Interview corner

**Q1. Why don't you store the fastest time between all pairs of junctions? Then each query is one lookup.**

<details><summary>Answer</summary>

Because of the size. 18 million junctions give 18 million × 18 million = 3.2 × 10¹⁴ pairs. With 4 bytes each, that's about 1,300 TB for Western Europe alone, and it would have to be calculated again when the traffic changes. Contraction hierarchies and cells are the middle way: store a few carefully chosen distances, so that a query combines some hundred or thousand of them. For a small number of important points, such as 1,000 warehouses, the complete table is a good idea: a million entries.
</details>

**Q2. A road is closed because of a flood. How fast does it disappear from all routes, step by step?**

<details><summary>Answer</summary>

A closure comes as a message from the authorities, or from users, confirmed by a person or by several independent reports. It is not a slow speed but an infinite time for this road. It goes the same way as live traffic: into the list of changes, which each route server gets within a minute. The server recalculates the cell and its parents, and all new searches avoid the road. For drivers on the way, the next check after at most two minutes finds that their route contains a closed road, and here we ignore the rule "gain at least 2 minutes". For danger I wouldn't wait for the check, but push a message to all trips whose list of roads contains this number. Phones without network don't know it, so the sign on the road always wins, and the app must find a new way locally.
</details>

**Q3. Nobody with our app is on a road. Is it free, or is it closed?**

<details><summary>Answer</summary>

We can't know from this minute alone. So I compare with the expected number. If usually 40 phones pass in 10 minutes and now there is none, that is strong evidence of a closure. If usually one phone passes per hour, zero means nothing. In the first case I'd lower the trust in the road, avoid it for new routes when a similar one exists, and look for an official message. In the second case I keep the usual speed. The mistake would be to show green because "there is no slow car".
</details>

**Q4. How do you offer alternative routes?**

<details><summary>Answer</summary>

The second-fastest route in the exact sense is useless: it's the best one with a detour around one block. A good alternative shares little with the best route, isn't much slower, and makes sense in itself. With a search from both ends, I already know many junctions that both sides have reached. Each gives a route "start – this junction – goal". I keep those that are at most, say, 25 % slower, share less than 80 % with the best route, and contain no silly loops. Then the arrival time model puts the rest in order, and I show at most two.
</details>

**Q5. What changes for a competitor with only 50,000 users?**

<details><summary>Answer</summary>

Tiles and routes work the same: open data, one server with an open-source engine, a CDN. What's missing is the traffic. 50,000 users leave nearly all roads without a phone at any given minute. So buy traffic data, or use only the usual speeds, and concentrate on something where live data matters less, for example cycling or hiking. This is the honest answer to "can't we build this in a month?": the picture and the route yes, the arrival time no.
</details>

**Q6. Your arrival times are good on average, but people in one city complain. How do you proceed?**

<details><summary>Answer</summary>

First split the numbers: by city, hour, length, type of road. I look at the share of bad promises and at the direction, too early or too late. Then I compare the prediction with the truth *per road* of these trips to find where the minutes are lost. Typical causes: a building site that isn't in the map, traffic lights and left turns that cost more than the model thinks, a ferry, motorbikes that are counted as cars (then cars are always later than promised), or the search for parking, which isn't a routing problem at all. Each of them has a different repair, so I wouldn't just train the model again.
</details>

## Exercises

### Exercise 1 — pictures for one city (easy)

A city at the equator has an area of 30 × 30 km. A customer wants raster tiles of 15 KB, levels 0 to 17, in 2 styles (day and night) and 3 languages. A tile on level 17 is 306 m wide. (a) How many tiles does level 17 need? (b) How many do all levels need together? (c) How much storage is this, and how much for vector tiles of 30 KB up to level 14 (width 2.45 km)?

<details><summary>Solution</summary>

(a) 30,000 / 306 ≈ 98 tiles in each direction, so 98² ≈ **9,600**.

(b) Each level above has a quarter: 9,600 × (1 + ¼ + 1/16 + …) ≈ 9,600 × 4/3 = **12,800**.

(c) Raster: 12,800 × 15 KB × 2 × 3 = **1.15 GB**. Vector: 30 / 2.45 ≈ 12.2, so about 150 tiles on level 14, 200 on all levels, × 30 KB = **6 MB**, for all styles and languages.

The factor is about 190. Three additional levels make 4³ = 64 times as many tiles, styles and languages another 6 times, and a vector tile is twice as large: 64 × 6 / 2 = 192. So the levels matter most.
</details>

### Exercise 2 — contract by hand (medium)

A map has five junctions: P–Q 2, Q–R 2, R–S 2, P–T 5, T–S 4, Q–T 4. Remove them in the order Q, R, T, P, S. (a) Which shortcuts do you add? (b) Query from P to S: what does each search see? (c) Unpack the route.

<details><summary>Solution</summary>

(a)

| Remove | Pairs | Add |
|---|---|---|
| Q (P 2, R 2, T 4) | P–R: 4, other way P–T–S–R = 11. P–T: 6, but the road takes 5. R–T: 6, and R–S–T takes 6 too: as fast, so it's a witness | **P–R = 4** (through Q) |
| R (S 2, P 4) | P–S: 6, other way P–T–S = 9 | **P–S = 6** (through R) |
| T (P 5, S 4) | P–S: 9, but the shortcut takes 6 | nothing |
| P, S | | nothing |

(b) P was removed after Q, R and T. So its only upward connection is P–S = 6. The search from P sees S at 6, and the search from S has nothing above it. Together: 6.

(c) P–S goes through R: P–R and R–S. P–R goes through Q. So P – Q – R – S, 2 + 2 + 2 = 6.

One connection was enough for the query. This is the extreme case of the idea: the preparation has already done the work.
</details>

### Exercise 3 — 99 phones in a handcart (medium)

In 2020 the artist Simon Weckert pulled a [handcart with 99 smartphones](https://www.simonweckert.com/googlemapshacks.html) through Berlin. According to him, the empty street turned red in Google Maps. Our rule "at least 3 different trips" doesn't help: there are 99. Find at least three signs that distinguish the handcart from a real jam, and say what each check costs in wrong decisions.

<details><summary>Solution</summary>

- **They move together.** In a real jam the phones are spread over some hundred metres and overtake each other. Here 99 phones have the same position and speed all the time. Count phones that move in one group as one vehicle. Cost: a full bus is also counted as one vehicle, which is right for traffic.
- **The others.** If 99 phones go at 4 km/h and two cars pass at 45 km/h, it isn't a jam. Look at the spread, not only at the median. Cost: motorbikes can pass a real jam, so use this only together with other signs.
- **The beginning.** A jam grows from a point backward, and the roads behind it get slower too. Here one place is slow, and it moves *forward* with walking speed. Cost: a slow tractor looks similar, but that is also not a jam.
- **The type of movement.** 4 km/h without stops and the vibrations of walking mean "on foot". Stop-and-go means a car. Cost: needs sensor data from the phone, so more battery and more private data.
- **The phones.** 99 trips that started at the same place in the same minute, perhaps with new accounts. Cost: a car park after a concert looks the same.

No sign is enough alone. Add them up to a trust value that reduces the weight of these phones, as in the formula with `trust`. Then a mistake makes the result less precise, but not completely wrong.
</details>

### Exercise 4 — add trains and buses (medium)

Users want routes by public transport. Why can't you simply add the railway lines as roads to the graph? Which data do you need, what does the search look for, and which part of our design can you use again?

<details><summary>Solution</summary>

A road can be used at any time. A train leaves at 9:04 or not at all. So the travel time depends on the minute in which you arrive at the station, and waiting is part of the trip. The best answer also has several sides: earliest arrival, few changes, little walking. One number isn't enough, so we return a few good compromises.

Data: timetables (many agencies publish them in the open format GTFS), walking ways between platforms, delays in real time.

Search: go through the trips in rounds. Round 1 finds all stops that can be reached without changing, round 2 those with one change, and so on, and for each stop keep the earliest arrival. After 4 or 5 rounds there's nothing better to find. This works directly on the timetable, without a graph of roads.

Use again: tiles, place search, walking routes from the door to the stop (the road graph with a walking profile), the pattern "cheap search first, model for the candidates", and live data through a stream. What doesn't help: the preparation with cells. The advantage of road maps is that few motorways carry most of the long trips, and timetables don't have this structure to the same degree.
</details>

### Exercise 5 — the electric car (hard)

An electric car has energy for 300 km, and the trip has 700 km. Find the fastest route *including* charging stops. Chargers have different power, and may be occupied. Charging from 10 to 60 % takes 20 minutes, and from 60 to 100 % takes 40. Describe how you'd calculate this with our route service, and where live data comes in.

<details><summary>Solution</summary>

**Idea:** don't search on roads, but on a small graph of chargers. Its nodes are the start, the goal and the chargers near the way. An edge exists if the car can drive from one to the other with its energy.

1. Get the fastest route without charging. Take all chargers up to, say, 10 km beside it. For 700 km perhaps 60.
2. Ask the route service for a table of times and energy between all 62 points. That's 62 × 62 ≈ 3,800 route searches. At 1.65 ms each, about 6 s on one core: too slow one by one. So use a method for tables (one search up from each of the 62 points, then combine at the common top junctions), divide the work over several cores, and leave out pairs that are more than 300 km apart.
3. Search on the small graph. The state is (charger, energy on arrival), with the energy in steps of 10 %. So about 62 × 10 = 620 states. An edge costs driving time + waiting time + charging time.
4. Because charging above 60 % is slow (20 minutes for the first 50 %, 40 for the last 40 %), the search will find by itself that two short stops are often better than one long one.

**Energy isn't distance.** It depends on speed, hills, temperature and wind. Going downhill, the car gets energy back, so an edge can have a *negative* energy cost. In step 3 that's harmless, because the search is ordered by time, which is always positive.

**Live data:** free places now, and a prediction for the moment of arrival, exactly as in section 6.7. Keep a reserve of 10 to 15 %, and during the trip compare the real use with the plan. If the car needs more than planned, calculate again *early*, while another charger is still in reach. And count your own advice: 30 cars that we send to a station with four places make a queue.
</details>

## Recap

- Three parts with three speeds: the picture (daily), the road graph (weekly), the traffic (each minute). Prepare what is stable, keep small what changes.
- Level *z* has 4^z tiles. Vector tiles are small, and the phone draws them. New versions get new addresses, per area.
- Dijkstra is right but visits everything that is nearer than the goal. Searching from both ends halves the work, A* helps a little.
- A contraction hierarchy removes junctions in the order of their importance. Shortcuts keep the travel times right, witnesses avoid shortcuts. The query only goes upward, from both ends.
- Cells separate the roads from the times. New traffic changes a few small tables, in less than a second.
- Map matching looks at the chain of points. Live times are mixed with usual ones, depending on the number of phones.
- An arrival time needs the traffic at the moment when you get there. Measure the share of bad promises, not only averages.
- Many users with the same advice make a new jam. Count your own advice, and change a route only for a clear gain.
- Positions show where people live. Cut, count, mix and delete.

## Go deeper

- [Route Planning in Transportation Networks (Bast and others, 2015)](https://arxiv.org/abs/1504.05140) — the survey behind sections 6.3 to 6.5. Tables 1 and 2 are worth an evening. Chapter 4 explains trains and buses.
- [Contraction Hierarchies (Geisberger, 2008)](https://ae.iti.kit.edu/download/diploma_thesis_geisberger.pdf) — the thesis that introduced the method, with the proof and rules for the order.
- [Hidden Markov Map Matching Through Noise and Sparseness (Newson and Krumm, 2009)](https://www.ismll.uni-hildesheim.de/lehre/semSpatial-10s/script/6.pdf) — eight readable pages, with a method for finding good values for the costs.
- [Traffic prediction with advanced Graph Neural Networks (DeepMind, 2020)](https://deepmind.google/blog/traffic-prediction-with-advanced-graph-neural-networks/) — supersegments and the problems of training them.
- [OSRM: running your own route server](https://github.com/Project-OSRM/osrm-backend/wiki/Running-OSRM) — try both methods with open data of your region.
- [Protomaps](https://docs.protomaps.com/basemaps/downloads) — the whole world as one file of vector tiles, which you can put into object storage.

**Next:** [case study 18 — Online shop and flash sales: Amazon](18_online_shop_and_flash_sales.md).
