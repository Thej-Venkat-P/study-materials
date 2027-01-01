# Systems in several regions — distance, disaster and the law

**10 · System design › Fundamentals · Lesson 20** · ~110 min · Level: Core · Prerequisites: [availability, RPO and RTO](02_scalability_availability_reliability.md), [load balancing](03_load_balancing_and_proxies.md), [replication](07_replication_partitioning_consistent_hashing.md), [consistency and consensus](08_consistency_cap_and_consensus.md) · updated: 2027-01-01

> **Companion lab:** [`20_multi_region_systems_lab.ipynb`](20_multi_region_systems_lab.ipynb) — switch a region off and count the lost writes, let two regions change the same number, and measure how long users go to a dead address.
> **Assignment:** [SD-20 · Online exams that survive the loss of a region](../03-assignments/SD-20_multi_region_systems.md).

## What you'll learn

- Decide whether a system needs a second region at all, and say what it costs.
- Compare five levels of preparation, from **backup and restore** to **active–active**.
- Add up the real duration of a failover: detect, decide, promote, redirect.
- Calculate what **asynchronous** replication loses and what **synchronous** replication costs over a distance.
- Give each user a **home region**, and keep user names unique in the whole world.
- Recognise conflicts between regions, and choose between avoiding, merging and refusing.
- Keep data in a country when a law or a contract demands it.
- Limit faults with **cells**, **shuffle sharding** and **static stability**.
- Plan a failover as an exercise that the team has practised, including the way back.

## Big picture

A bakery opens a second shop in another city. The recipes are copied in an hour. The staff can be hired. But who keeps the *order book*? If a customer orders a wedding cake in one shop and changes it in the other, both shops need the same page. They can telephone for each order, which is slow. Or they can send each other copies every evening, and sometimes two people change the same order on the same day.

It is the same with software. A **region** is a place with several data centres, for example Frankfurt or Singapore. Inside a region there are **zones**: separate buildings with their own power, about one millisecond apart. Programs are easy to start in a second region. The data is the hard part, and most of this lesson is about it.

The running example is **Lingo**, an app for learning languages:

| Fact about Lingo | Number |
|---|---|
| users per day | 20 million: 50 % in Europe, 30 % in America, 20 % in Asia |
| requests | 50 per user and day → 10,000/s on average, **30,000/s at peak** |
| of these, writes | 10 per user and day → 2,000/s on average, **6,000/s at peak** |
| today | one region, Frankfurt, with three zones |

Round trips in this lesson: 20 ms from a user to a near region, 25 ms between two regions of one continent, and 150 ms between continents.

There are three good reasons for a second region, and each leads to a different design:

```mermaid
flowchart TD
    Q["Why a second region?"] --> D["Distance<br/>far users wait"]
    Q --> F["Disaster<br/>a region can fail"]
    Q --> L["Law or contract<br/>data must stay"]
    D --> D1["CDN and edge first,<br/>then copies for reading,<br/>then home regions"]
    F --> F1["a prepared region<br/>that can take over"]
    L --> L1["a separate system<br/>for each area"]
```

*Reading the diagram:* ask for the reason first. Someone who wants to protect Lingo against a disaster doesn't need servers in Asia: a second region in Europe is enough, and it is much simpler. Someone who wants to please users in Asia gets no protection from a copy that only serves reads.

## 1. Do you need it at all?

The honest default is: **one region with three zones, a CDN, and backups in another region.** Zones already protect against the common failures: a broken machine, a fire in one building, a cut power line. The loss of a whole region is rare, and it usually ends after hours.

What a second region costs:

- **Servers that wait**, or that work at half load so that they can take over.
- **A second copy of all data**, and the traffic between the regions, which cloud providers charge per gigabyte.
- **More complicated programs.** Each feature must answer: what if this data is two seconds old? What if two regions change it?
- **More work in operations.** Two of everything to update, to monitor and to rehearse. For a small team, this is the largest part.

And there is something that a second region doesn't protect against: **your own mistakes**. A wrong release or a wrong configuration that goes to all regions at once breaks all regions at once. So release in one region first, wait, and continue with the next.

Lingo's path is typical:

| Step | Situation | What is enough |
|---|---|---|
| 1 | most users in Europe | one region, three zones. CDN for pictures and sound, an edge that accepts connections near the users ([lesson 03](03_load_balancing_and_proxies.md)). Backups in Dublin |
| 2 | many users in America and Asia complain about waiting | copies for reading in Virginia and Singapore. Writes still go to Frankfurt |
| 3 | contracts demand that data stays in the area, and an outage of Europe must not stop Asia | a home region for each user |

Go to the next step only when a measurement or a contract forces you.

> **Interview tip.** If nobody mentions several regions, say: "I start with one region and three zones, with backups elsewhere. Do we have users on other continents, legal rules about the location, or a recovery time that one region can't give?" This shows more understanding than drawing five regions.

## 2. Five levels of preparation

[Lesson 02](02_scalability_availability_reliability.md) introduced two numbers: the **RPO** (how much data may be lost, measured in time) and the **RTO** (how long the service may be gone). It also showed the four strategies from the [AWS whitepaper on disaster recovery](https://docs.aws.amazon.com/whitepapers/latest/disaster-recovery-workloads-on-aws/disaster-recovery-options-in-the-cloud.html). Here we look at them more closely, and we split the standby into a small and a full one.

The words **active–passive** and **active–active** describe who serves users. *Active–passive:* one region serves everybody, the other waits. *Active–active:* both serve users all the time.

| Level | What runs in the second region | On the day of the failure | RPO | RTO | Cost, one region = 100 |
|---|---|---|---|---|---|
| **Backup and restore** | nothing, only files | create everything from scripts, load the data | hours, or minutes if the log is shipped | hours | 105 |
| **Pilot light** | a live copy of the data, no app servers | start the servers, then redirect | seconds to minutes | tens of minutes | 130 |
| **Warm standby** | everything, but small | redirect, then enlarge | seconds to minutes | minutes | 145 |
| **Hot standby** | everything in full size | redirect | seconds | minutes, mostly for deciding | 200 |
| **Active–active** | everything, and it serves users | redirect the users of the lost region | seconds; zero only with synchronous copies | seconds to minutes | 200 or more |

The costs are our own rough estimate. It assumes that servers make up 60 % of Lingo's bill and data 40 %, that a live copy on smaller machines costs three quarters of the original, and that the warm standby has a quarter of the servers. Traffic and people come on top.

Three details that are often confused:

- **Pilot light or warm standby?** The whitepaper draws the line like this: a pilot light can't answer a single request until you have done something, because its servers are off. A warm standby answers at once, only not for everybody.
- **Enlarging needs a working cloud.** When a region fails, many companies start servers in the neighbouring region at the same moment. Perhaps there are none left. A level that depends on "then we start 50 servers" has a real risk (section 8).
- **Active–active isn't free capacity.** With two regions, each must be able to carry *everybody*, so both run at less than half load. With three regions, two must carry everybody, so each needs half of the total: 150 % of the servers instead of 200 %. But now there are three copies of the data.

And all five need **backups** as well. A replica copies a wrong `DELETE` within a second. Only an older copy helps against mistakes and attackers.

## 3. Sending users to a region

[Lesson 03](03_load_balancing_and_proxies.md) explained the two basic tools, DNS and anycast. For a failover, one question matters: how long do users still go to the old place?

| Way | How a failover works | Delay after the decision |
|---|---|---|
| **DNS** | the name gets a new address | up to the TTL (the time that an answer may be cached), and longer for some: [a few resolvers ignore the TTL](https://sre.google/sre-book/load-balancing-frontend/) |
| **Anycast or a global load balancer** | the address stays the same, and the network behind it sends the traffic elsewhere. One example is [AWS Global Accelerator](https://docs.aws.amazon.com/global-accelerator/latest/dg/what-is-global-accelerator.html) | seconds |
| **The client knows several addresses** | the app tries the second address after two failures | seconds, but only for your own app, not for a browser that opens your page for the first time |

For DNS records that take part in a failover, [Amazon's advice for Route 53](https://docs.aws.amazon.com/Route53/latest/DeveloperGuide/best-practices-dns.html) is a TTL of 60 or 120 seconds. Shorter means more questions to the name servers, longer means a longer outage.

Now add up **all** parts of a failover. This is the calculation that most plans forget:

| Part | Automatic | With a person |
|---|---|---|
| Detect: three failed checks, 10 s apart | 30 s | 30 s |
| Decide | 0 s | 5 min (wake up, log in, look, decide) |
| Promote the copy of the database | 60 s | 60 s |
| Redirect with a TTL of 60 s | 60 s | 60 s |
| **Sum** | **2.5 min** | **7.5 min** |

The parts that people love to optimise are promotion and TTL. But the decision is the longest part. Section 9 returns to the question of who decides.

Two rules for health checks between regions:

- **Check from outside, from several places.** A check inside Frankfurt says "all healthy" while the whole world can't reach Frankfurt.
- **If all regions look sick, the check is probably broken.** Then keep sending traffic as before. This is called *fail open*.

## 4. Copying data over a distance

### Asynchronous: fast, and a little is lost

With **asynchronous replication**, the primary confirms a write at once and sends it to the other region afterwards:

```mermaid
sequenceDiagram
    participant U as User
    participant F as Frankfurt (primary)
    participant D as Dublin (copy)
    U->>F: lesson 12 finished
    F-->>U: saved
    F->>D: lesson 12 finished
    U->>F: lesson 13 finished
    F-->>U: saved
    Note over F: the region fails,<br/>lesson 13 was never sent
    Note over D: becomes the primary,<br/>knows only lesson 12
    U->>D: show my progress
    D-->>U: lesson 12
```

*Reading the diagram:* the user was told "saved" twice, and one of the two is gone. This is not a bug. It is what asynchronous replication promises.

The size of the loss is easy to estimate:

> **lost writes ≈ writes per second × replication lag in seconds**

Europe makes half of Lingo's writes, so 3,000 per second at peak. With a lag of half a second, a failover loses about 1,500 writes. Is that acceptable? For finished exercises, yes. For paid subscriptions, no.

But the lag isn't a constant. It grows when the primary is under heavy load and when the network has problems, and failures often come at just such moments. In the [lab](20_multi_region_systems_lab.ipynb) the copy is normally 0.08 seconds behind. During an import, the same copy is 30 seconds behind, and a failover would lose 18,000 writes instead of 30. So:

- Measure the lag all the time, and set the alarm on its **maximum**.
- Slow down imports and large jobs when the copy falls behind.
- Some databases can enforce a limit. Aurora PostgreSQL has a [parameter for the largest allowed loss](https://docs.aws.amazon.com/AmazonRDS/latest/AuroraUserGuide/aurora-global-database-disaster-recovery.html): if all copies are further behind, the primary makes commits wait. You exchange a little availability for a limit on the loss.

### Synchronous: nothing is lost, and everybody waits

With **synchronous replication**, the primary confirms only when the other region has stored the write. So RPO = 0 for everything that was confirmed. The price is at least one round trip per write:

| Second copy in … | Extra time per write | Writes per second on *one* row |
|---|---|---|
| another zone | 1 ms | 1,000 |
| another region, same continent | 25 ms | 40 |
| another continent | 150 ms | 7 |

The last column surprises many people. A transaction that changes a row keeps it locked until the confirmation arrives. So changes of the same row wait in a line. For rows that only one user changes, 150 ms is merely slow. For a counter that everybody changes, it is the end.

There is a second price. If the other region can't be reached, what should the primary do? If it waits, then the failure of *either* region stops all writes, and two regions are *less* available than one. If it continues alone, the RPO is no longer zero.

### A majority: three regions, two must agree

The way out is a third place. Each write counts when **two of three** regions have it. One region may fail, and the other two go on without losing anything and without a dispute about who is right. This is the **quorum** from [lesson 08](08_consistency_cap_and_consensus.md), stretched over regions. The third region can be a **witness**: it stores the log and votes, but it serves no users.

Two products as examples, as of January 2027:

- In [Google Spanner's multi-region configurations](https://docs.cloud.google.com/spanner/docs/instance-configurations), a write needs the agreement of replicas in two regions.
- [DynamoDB global tables with strong consistency](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/global-tables-mrsc.html) use exactly three regions, as three replicas or as two replicas and a witness. A write is stored in at least one other region before it is confirmed. Transactions aren't supported in this mode.

The waiting time is the round trip to the *nearest* other region. So with Frankfurt, Dublin and Paris it is about 25 ms or less, and with Frankfurt, Virginia and Singapore it is that of the nearer one, often around 100 ms.

### Keep the program next to its database

One request often needs several questions to the database, one after the other. With ten questions and 0.5 ms each, this is 5 ms. If the app server is in Virginia and the database in Frankfurt, it is 10 × 150 ms = **1.5 seconds**. So send the user's *request* over the ocean once, to an app server beside the database. Never send the single questions.

This also matters for a failover: if only the database moves to another region and the app servers stay, the system is "up" and unusable. Move both together.

### Summary

| Way | Write waits for | RPO | If the connection breaks | Good for |
|---|---|---|---|---|
| asynchronous | the own region | the lag: normally under a second, sometimes much more | writes go on, the lag grows | most data |
| synchronous, two regions | the other region | 0 | writes stop, or the promise ends | small, valuable data at a short distance |
| majority of three | the nearest other region | 0 | writes go on with two regions | data that may never be lost or contradict itself |

## 5. A home region for each user

Most data in Lingo belongs to *one* user: progress, settings, learned words. A person is in one place at a time. So give each user a **home region** and let only this region write their data. A user in Singapore gets 20 ms for reading and for writing, and there are no conflicts, because each row still has exactly one writer. The data is partitioned, and the partition key is the region.

```mermaid
flowchart LR
    A["Ana, home EU"] --> E1["Edge near Ana<br/>reads the home from the token"]
    K["Kenji, home Asia,<br/>travels in Europe"] --> E2["Edge near Kenji<br/>reads the home from the token"]
    E1 -->|"20 ms"| EU["Region Frankfurt<br/>all users with home EU"]
    E2 -->|"about 170 ms"| AS["Region Singapore<br/>all users with home Asia"]
    EU -. "public profiles,<br/>team points" .-> AS
    AS -. "public profiles,<br/>team points" .-> EU
```

*Reading the diagram:* the home belongs to the *user*, not to the place where the user is today. Kenji's requests travel far for two weeks, and that is fine. Moving his data for a holiday would be more work and more risk.

The AWS whitepaper calls this strategy *write partitioned*. The two alternatives are *write global* (one region takes all writes) and *write local* (each region takes every write, section 6).

**How does the edge know the home?** At sign-in, a directory answers the question "which home has this user?", and the answer goes into the access token. The directory is small: 100 million users × 30 bytes = 3 GB. It changes rarely, so each region keeps a complete copy.

**What about data of other users?** Ana sees the profile pictures and points of her friend Kenji. Two ways:

- Ask Singapore when needed: always fresh, 150 ms slower, and broken when Singapore is down.
- Send small public parts (name, picture, points) to all regions as events: fast, and a few seconds old. Lingo does this, if the rules of section 7 allow it.

**Moving a user for good.** Ana emigrates to Japan. Her data moves like a partition in [lesson 07](07_replication_partitioning_consistent_hashing.md), only smaller:

1. Mark the user as "moving" in the old region. Writes wait, for a few seconds.
2. Copy the data to the new region and compare a checksum.
3. Change the directory. The entry has a version number, so that nobody can bring back an old one.
4. The old region answers late requests with "moved, ask Singapore".
5. Delete the old data after some days, when the copy has proved itself.

**Who did this in real life?** Instagram had data centres in the United States and added some in Europe. A complete copy in all eight data centres would have needed answers from five of them for each majority, over the ocean. So they [split the Cassandra data](https://opensource.com/article/18/10/instagram-scaled-infrastructure) into a part for the US and a part for Europe (2018). The [Instagram case study](../02-case-studies/15_photo_sharing_instagram.md) designs such a system in detail.

### Names that are unique in the whole world

Home regions have one weak point: rules that concern *all* users together. The name `ana` may exist only once. Frankfurt and Singapore can both check their own table, find nothing and both say yes.

The rule is: **for each name, exactly one place decides.** Two ways:

- **One region for all names.** Simple. New users in Asia wait one far round trip, once in their life. If this region fails, nobody can register, but everybody can learn. For almost every company this is the right answer.
- **The owner follows from the name:** `hash(name) % 3` chooses the region. The load is spread, and only a third of the names is affected by a failure. Exercise 4 of the lab builds it.

Registration then has two steps, because the name and the user live in different regions: reserve the name for 10 minutes, create the user in the home region, confirm the reservation. If the middle step fails, the reservation expires by itself. This is a small **saga** (lesson 08).

Technical IDs don't have this problem. They are made so that regions never need to ask each other: [lesson 19](19_unique_ids_and_clocks.md).

## 6. When two regions change the same thing

Sometimes one writer per row isn't enough. A team collects points from three continents. Or each region must accept every write, even if it is cut off from the others. Then two regions can change the same row at the same time, and afterwards they must agree on one value.

### Last write wins, and the other one is lost

The simplest rule compares times: the later write survives. It is called **last write wins** (LWW). Look at a team total that is stored as one number:

| Time | Frankfurt | Virginia |
|---|---|---|
| 10:00:00.0 | total = 100 | total = 100 |
| 10:00:01.0 | Ana earns 10, writes **110** | |
| 10:00:01.1 | | Bob earns 20, writes **120** |
| 10:00:01.3 | receives 120, which is later: total = 120 | receives 110, which is earlier: total = 120 |

Both regions agree, no error appears, and Ana's points have vanished. The right total is 130. Three things make it worse:

- **Clocks.** If Virginia's clock is 2 seconds fast, its writes win against newer ones from Frankfurt ([lesson 19](19_unique_ids_and_clocks.md) explains why clocks differ).
- **Whole rows.** In [DynamoDB's global tables with eventual consistency](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/global-tables-mrec.html) the winner is chosen for the entire item, not for each attribute (as of January 2027). If one region changes the name and another one the picture, one change disappears.
- **Checks are local.** "Write only if the seat is free" is checked against the region's own copy. Two regions can both say yes.

Last write wins is fine where the newest value simply replaces the old one and a lost change does little harm: "last seen at", a chosen colour, a cached value.

### Three better answers

**1. Avoid the conflict.** One writer for each row: a home region, or one region that decides. Try this first.

**2. Store data that can be merged.** Don't store the *result*, store what each side *contributed*. For the team total, each region keeps its own sum:

| | Frankfurt's part | Virginia's part | Total |
|---|---|---|---|
| start | 60 | 40 | 100 |
| Frankfurt after Ana's 10 points | **70** | 40 | 110 |
| Virginia after Bob's 20 points | 60 | **60** | 120 |
| after the exchange: the larger value of each part | 70 | 60 | **130** |

This is a **G-counter**, the simplest **CRDT** (*conflict-free replicated data type*). A CRDT is a data type with a merge rule that gives the same result in every order, and also when a message arrives twice. Others are:

- a **PN-counter**, which has a second row of numbers for what was taken away;
- a **set** in which each added element has its own ID, so that a deletion removes only the elements that the deleter has seen;
- text that several people can edit, see [DP-04](../03-assignments/DP-04_collaborative_editor_google_docs.md).

You can buy this as well: [Redis Active-Active databases](https://redis.io/docs/latest/operate/rs/databases/active-active/) use CRDTs inside. The price is extra data per value, and notes about deleted things that must be kept for a while.

Often a simpler idea is enough. Lingo's *streak* is the number of days in a row on which a user has learned. As a number, "41" and "42" are in conflict. As a **set of days**, the two sides are just united, and the streak is calculated from the set. *Store events, not results.*

**3. Refuse.** Some rules can't be merged at all: the last seat, a balance that must not fall below zero, a unique name. If both regions sold the last seat, no merge rule brings it back. Then one place must decide, and if it can't be reached, the honest answer is "please try later". A useful trick in between is to divide the stock: 60 seats may be sold by Frankfurt and 40 by Virginia, without asking. [Case study 02](../02-case-studies/02_rate_limiter_service.md) does this with rate limits.

### Lingo's decisions

| Data | Who writes | Decision |
|---|---|---|
| courses, texts, sound | editors | one region writes, copies everywhere, CDN |
| progress, learned words | the user | home region; stored as events, so that they can be merged after a failover |
| team points | members on all continents | one counter per region, merged |
| profile picture, colour | the user | home region; last write wins is good enough |
| user name | new users | one region decides |
| subscription, payment | user and payment provider | one region with a synchronous copy; refuse if it can't be reached |

The table is the real answer to "is your system active–active?" It is never one answer for a whole system. It is one answer for each kind of data.

## 7. Data that must stay in a country

Laws and contracts can say where data may be stored. This is called **data residency**. Engineers don't decide what a law means; ask a lawyer. But you must know which questions to ask, because the answer changes the design. Two examples:

- **India, payment data.** The central bank demanded in April 2018 that data about payments is stored only in India. Its [answers to frequent questions](https://www.rbi.org.in/Scripts/FAQView.aspx?Id=130) of June 2019 add: processing abroad is possible, but then the data must be deleted there and brought back to India within one business day or 24 hours, whichever comes first.
- **European Union, personal data.** It may leave the European Economic Area only under [certain conditions](https://commission.europa.eu/law/law-topic/data-protection/international-dimension-data-protection/rules-international-data-transfers_en), for example if the Commission has recognised the other country's protection as adequate, or with standard contract clauses. Even *looking* at the data from another country [can count as a transfer](https://edpb.europa.eu/system/files/2023-02/edpb_guidelines_05-2021_interplay_between_the_application_of_art3-chapter_v_of_the_gdpr_v2_en_0.pdf), for example when a support company outside the area opens a customer's record. The same guideline says that an employee on a business trip is not such a case, because no other company receives the data.

Home regions fit well here: the home is then given by the law, not by the distance. Five places where the data escapes anyway:

1. **Backups and replicas.** The second region must be in the same area. For the EU that is Frankfurt and Dublin, and for India Mumbai and Hyderabad. Virginia as the standby for Frankfurt would be a problem.
2. **Logs and traces.** They contain e-mail addresses and IDs, and often flow into one central tool.
3. **Analytics.** The data warehouse collects everything in one place. Send only totals, or keep a warehouse per area.
4. **Other companies:** e-mail provider, error reports, an AI model that is called through an API. Where are *their* servers?
5. **People.** Somebody at a support company in another country opens a customer's page.

What may be global? Lingo keeps worldwide: course content, random user IDs with their home region, and totals. Everything else stays at home. User names and public profiles are a borderline case: people show them on purpose, but they are still personal data. So this is a question for the lawyers too, and a smaller answer exists: share only a hash of each name, which is enough to find out whether a name is taken. A short table with "data, area, reason, where are the copies" belongs in every design with such rules.

There is one conflict to mention in an interview: the law says "only in this country", and your cloud provider has only one region there. Then the choices are a second provider in the same country, your own data centre for the copy, or a longer RTO that everybody has agreed to.

## 8. Making failures small

A second region helps when everything is broken. More often, only a part is broken, and it pulls the rest down. Four ideas limit this.

### Cells

Ships are divided by walls, so that one hole doesn't sink them. A **cell** is a complete small copy of the system (app servers, cache, database, queue) for a part of the customers. Cells share nothing with each other.

```mermaid
flowchart TD
    R["Cell router<br/>customer number to cell, nothing else"] --> C1
    R --> C2
    R --> C3
    subgraph C1["Cell 1: customers 1 to 10,000"]
        A1["App servers"] --> D1[("Database")]
    end
    subgraph C2["Cell 2: customers 10,001 to 20,000"]
        A2["App servers"] --> D2[("Database")]
    end
    subgraph C3["Cell 3: first for new releases"]
        A3["App servers"] --> D3[("Database")]
    end
```

*Reading the diagram:* with 10 cells, a fault in one cell leaves 90 % of the customers untouched ([AWS on cell-based architecture](https://docs.aws.amazon.com/wellarchitected/latest/reducing-scope-of-impact-with-cell-based-architecture/what-is-a-cell-based-architecture.html)). A release goes to one cell first. And because a cell has a fixed maximum size, you can test it at full load, which is impossible for a system that grows without limit. You grow by adding cells.

The router is the only shared part, so it must be as simple as possible: one table, no business logic. The price: many small databases to operate, free capacity in each cell, and questions over all customers need a separate place. A home region is a very large cell. Both ideas combine well: three regions with several cells each.

### Shuffle sharding

Cells put customers into fixed groups. If one customer sends requests that crash servers, the whole group suffers. **Shuffle sharding** gives each customer their own random *combination* of servers. The [example of the Amazon Builders' Library](https://builder.aws.com/content/3F06NpJ8YeoIGP8VHTw4n81pFn8/workload-isolation-using-shuffle-sharding) has 8 servers, and each customer gets 2 of them:

- There are 8 × 7 ÷ 2 = **28 different pairs**.
- If a customer destroys both of their servers, only customers with the *same pair* lose everything: 1/28 = **3.6 %**. With four fixed cells of two servers, it would be 25 %.
- Customers who share *one* of the two servers still have the other one. Their client must try it, so retries with a limit are part of the idea ([lesson 12](12_resilience_patterns.md)).

The effect grows fast with the numbers. Amazon's DNS service has 2,048 virtual name servers and gives 4 of them to each domain: about 730 *billion* combinations.

### Control plane and data plane

Many systems have two halves:

- The **data plane** does the daily work: answer a DNS question, serve a request, read a row.
- The **control plane** makes changes: start a server, create a database, change a DNS record.

The control plane is more complicated and is used less, so it fails more often. The rule for emergencies: **a failover may only need the data plane.** The AWS whitepaper says the same. Three examples:

| Plan | Needs in the emergency | Better |
|---|---|---|
| "We start 50 servers in Dublin" | the control plane for servers, and free machines | the servers are already running |
| "We change the DNS record with a script" | the control plane of the DNS service | records for both regions exist already, and a health check or a prepared switch chooses |
| "We roll out a new configuration" | the deployment system, which perhaps runs in Frankfurt | both regions have the configuration, and a flag changes it |

### Static stability

A system is **statically stable** if it continues unchanged when something that it depends on fails. Nothing must be started, nothing must be decided. The [Builders' Library](https://builder.aws.com/content/3K9SiqiJ369TGkkGzqPM95BuYWI/static-stability-using-availability-zones) uses this example: a service needs 6 servers and runs 9 in three zones. Each zone carries a third, at 66 % of its capacity. If a zone fails, 6 servers remain, and that is enough *without any action*. The price is 50 % more servers.

Look for hidden dependencies too. In October 2025, a fault in the DNS automation of DynamoDB disturbed Amazon's region in Virginia for more than half a day. According to [Amazon's report](https://aws.amazon.com/message/101925/), customers in *other* regions also had trouble: some couldn't sign in to the console, and users of the Redshift warehouse in all regions couldn't run queries with a certain kind of sign-in, because the program called a service in Virginia. So ask for each region: which sign-in, which secrets, which licence server, which deployment tool does it need, and where do *those* run?

## 9. The failover as a practised procedure

### A real day: GitHub, 21 October 2018

GitHub's databases had their primaries on the East Coast of the United States and copies on the West Coast. At 22:52 UTC, during planned work on a network device, the connection was gone for **43 seconds**. [GitHub's own report](https://github.blog/news-insights/company-news/oct21-post-incident-analysis/) describes what followed:

```mermaid
sequenceDiagram
    participant E as Databases East
    participant O as Failover tool
    participant W as Databases West
    participant A as App servers East
    A->>E: writes, as usual
    Note over E,W: connection is gone for 43 seconds
    Note over E: a few seconds of writes<br/>were never sent to the West
    O->>W: a majority agrees, you are the primary
    Note over E,W: connection is back
    A->>W: new writes cross the country
    Note over E,W: each side has writes<br/>that the other one doesn't have
```

*Reading the diagram:* the tool did exactly what it was configured to do. But the decision for the whole country was made because of 43 seconds. Afterwards the primaries were in the West and many app servers in the East, so each database question crossed the continent, which those programs couldn't bear. And going back wasn't possible without losing one of the two histories. For one of the busiest groups of databases, the affected time contained 954 writes.

GitHub decided to protect the data and take longer: restore backups, let the copies catch up, then switch back. The service was limited for **24 hours and 11 minutes**. Later they configured the tool so that it doesn't promote a primary in another region any more.

Three lessons for every design:

1. A short network fault is much more common than a lost region. An automatic failover across regions must not react to it.
2. Going there is easy, coming back is hard.
3. App servers and databases must move together.

### Who decides?

| | Automatic | A person presses a button |
|---|---|---|
| Inside a region, between zones | **yes**: short distance, synchronous copy, nothing is lost | too slow |
| Between regions, asynchronous copy | risky: it reacts to short faults and loses writes | **the usual choice** |
| Between regions, majority of three | **yes**: no confirmed write is lost, and only one side has the majority | not necessary |

"A person decides" doesn't mean "a person types commands". The person answers one question: *is it better to lose the last seconds and continue, or to wait?* All steps afterwards are a tested script. Write down in advance who may decide, and who is the second person if the first one doesn't answer. Write down a limit as well, for example: "If the region hasn't been reachable from three places for 5 minutes and no end is announced, we switch."

### The steps

1. **Confirm** with checks from outside that it isn't the monitoring that is broken.
2. **Look at the lag** of the copy and write down the number: this is what you will lose.
3. **Stop the old primary.** This is **fencing**. Take its right to write away: close its network access, let its **lease** run out, or raise the **epoch**, a number that increases with each new primary and that the storage compares with every write ([lesson 08](08_consistency_cap_and_consensus.md)). If you skip this step, you risk a **split brain**: two primaries at the same time.
4. **Promote** the copy.
5. **Redirect** the users, and watch the load. Empty caches in the new region can overload the database, so let the traffic grow in steps if possible.
6. **Tell people:** status page, support, customers.

An isolated region can't be asked to stop, because nobody can reach it. That is why leases are useful: they end without a message. The new primary waits until the old lease must be over.

### Going back

The old region returns after three hours. It has some writes that were never copied, and it misses three hours of new ones.

1. Keep it fenced. It must not serve users, not even for reading.
2. **Save its last writes** before anything is overwritten.
3. Compare: what exists only there? Events such as "lesson 13 finished" are added again. Real conflicts go to a list for people. Exercise 5 of the lab is this comparison.
4. Make it a new copy of the current primary and wait until the lag is small.
5. Switch back on a quiet day as a **planned switchover**: stop writes for some seconds, wait until the copy has everything, change the roles. So nothing is lost. Or don't switch back: if both regions are equal, the new one can simply stay.

### Practise it

A failover that has never been tried doesn't work. Passwords have expired, a list of permitted addresses is old, a new service was forgotten, the second region is too small.

- **Every quarter:** a planned switchover in working hours, with the whole team. Measure each part: detect, decide, promote, redirect.
- **Better:** change the active region regularly, for example every month. Then the second region is never a stranger.
- **Every month:** restore a backup into an empty database and count the rows.
- **After each drill:** compare the measured RTO and RPO with the promised ones, and correct either the system or the promise.

## Visualize it

Lingo after step 3, at peak load. Each continent is its own system with a second region nearby, and only a few things are shared.

```mermaid
flowchart TD
    U["20 million users per day<br/>30,000 requests per second"] --> E["Edge and CDN<br/>sends each user to the home region"]
    E -->|"15,000/s, 3,000 writes"| EU["Europe: Frankfurt<br/>38 app servers"]
    E -->|"9,000/s, 1,800 writes"| AM["America: Virginia<br/>23 app servers"]
    E -->|"6,000/s, 1,200 writes"| AS["Asia: Singapore<br/>15 app servers"]
    EU -. "asynchronous, 25 ms" .-> EU2[("Dublin<br/>pilot light")]
    AM -. "asynchronous" .-> AM2[("Ohio<br/>pilot light")]
    AS -. "asynchronous" .-> AS2[("Tokyo<br/>pilot light")]
    EU --- G["Shared: user names,<br/>directory of homes,<br/>courses, team points"]
    AM --- G
    AS --- G
```

*Reading the diagram:* the app servers are calculated with 600 requests per second each, plus half as many again, so that one of three zones can fail. Together they are 76. One single region would need 75. So home regions hardly cost more *servers*, because each user is served only once. What grows is the number of databases, the work of the team, and the shared box at the bottom, which needs the most careful design. If Frankfurt fails, half of the users wait until Dublin has started its servers, and the other half notice nothing.

## Common mistakes

- **Several regions by reflex.** The team pays for complexity that nobody needs. → Name the reason: distance, disaster or law. Without one of them, take one region with three zones and backups elsewhere.
- **"RPO is zero, because we replicate."** Asynchronous copies lose the lag. → Say how large the lag is at the worst hour, or copy synchronously what may not be lost.
- **Two regions with 70 % load each.** After a failover, one of them gets 140 %. → Each must be able to carry what is left over, and you test this.
- **Last write wins as the default setting.** It loses data without an error. → Decide for each kind of data: avoid, merge or refuse.
- **Forgetting the shared parts.** Sign-in, secrets, DNS or the deployment tool live in one region. → Switch a region off in a test, and see what else stops.
- **A failover that must first start servers.** In a large outage, there may be none. → Keep the capacity running for everything whose RTO is short.
- **Not fencing the old region.** It comes back and accepts writes. → Lease or epoch, and a check in the storage.
- **Only the database moves.** Then each query crosses the ocean. → Move app servers and data together.
- **A plan without the way back and without a drill.** → Practise both, and measure.

## Interview corner

**Q1. When would you *not* use several regions?**

<details><summary>Answer</summary>

When the users are on one continent, no law or contract asks for it, and the business can bear some hours of outage in a rare disaster. Three zones in one region cover the common failures. I add a CDN for far users and encrypted backups in another region, and I rehearse the restore. That costs about 5 % more, not 100 %. I would mention the trigger that changes my mind: a promised RTO below one hour for the loss of a region, many users on another continent who mainly write, or a residency rule.
</details>

**Q2. What is the difference between pilot light, warm standby and active–active?**

<details><summary>Answer</summary>

In all three, the data is copied all the time. With a pilot light, the app servers are off, so I must start them before the first request can be answered: tens of minutes. A warm standby is a complete but small system. It can answer at once and must grow for the full load. In active–active, both regions serve users all the time, so a failover only moves users. But each region needs free capacity, and I must solve conflicting writes. I also ask whether the control plane of the cloud must work for my plan. For a pilot light it must.
</details>

**Q3. The customer wants an RPO of zero between Europe and the US. What do you answer?**

<details><summary>Answer</summary>

It is possible, and it has a price. Each write must be stored on the other side of the ocean before I confirm it, so about 100 to 150 ms more per write, and only around 7 to 10 changes per second on the same row. Also, with only two regions, a broken connection forces me to stop writing or to break the promise, so I need a third region for a majority.

Then I ask which data needs it. Usually it is a small part, such as payments. And I ask whether the second region can be on the same continent: 25 ms instead of 150, and still a different city and power grid. The rest gets an RPO of a few seconds.
</details>

**Q4. Two regions accept writes for the same data. How do you handle conflicts?**

<details><summary>Answer</summary>

First I try to avoid them: one home region per user, so that each row has one writer. Where many people write the same thing, I store contributions instead of results, for example one sum per region, or a set of events. These can be merged in any order. Where a rule concerns everybody, like the last seat or a unique name, merging is impossible, so one place decides, or I divide the stock between the regions. Last write wins I use only where a lost change does no harm, because it discards data silently and depends on clocks.
</details>

**Q5. How do you guarantee unique user names over three regions?**

<details><summary>Answer</summary>

For each name, exactly one place decides. The simplest version is one region with a unique index. Registration is rare, so 150 ms more don't matter. If I need more availability, a hash of the name chooses the owner region. The user is then created in two steps: reserve the name with an expiry time, create the account in the home region, confirm. I normalise the name first (lower case, similar characters), and I make the request repeatable, so that a retry by the same user succeeds. The same pattern works for e-mail addresses.
</details>

**Q6. Should a failover between regions be automatic?**

<details><summary>Answer</summary>

It depends on the replication. With a majority of three regions, yes: no confirmed write is lost, and only one side can have the majority. With an asynchronous copy, a failover loses the last seconds and is hard to reverse, and most interruptions are short network faults. So I let a person decide and automate everything after the decision. GitHub's incident in 2018 is the example: 43 seconds without a connection led to an automatic change of the primary and to 24 hours of limited service. Between zones, I always do it automatically.
</details>

**Q7. You have switched to the second region. Now the first one is back. What do you do?**

<details><summary>Answer</summary>

I keep it fenced, because it believes that it is the primary. I save the writes that were never copied, compare them with the current state, bring back what can be added safely, and give real conflicts to people. Then I rebuild the region as a copy of the current primary and let it catch up. Going back is a planned switchover at a quiet time: stop writing briefly, wait for a lag of zero, change the roles. If both regions are equal, I don't go back at all.
</details>

## Exercises

### Exercise 1 — add up a failover (easy)

A shop promises an RTO of 5 minutes for the loss of a region. Checks run every 30 seconds, and three must fail. The person on call usually needs 6 minutes to decide. The database needs 1 minute for the promotion. The DNS TTL is 300 seconds. How long does a failover take in the worst case? The team wants to buy a faster database for the promotion. What do you suggest instead?

<details><summary>Solution</summary>

90 s + 360 s + 60 s + 300 s = 810 s = **13.5 minutes**, almost three times the promise.

A promotion in 30 seconds saves only half a minute. Better:

- TTL of 60 s: saves 4 minutes and costs almost nothing.
- Checks every 10 s: saves 1 minute.
- The decision: one page with all information, a written limit, and one button. Perhaps 2 minutes instead of 6.

New sum: 30 + 120 + 60 + 60 = **4.5 minutes**. It fits, but hardly. And some caches ignore the TTL, so the promise should say "for 95 % of the users", or the team uses a global load balancer with a fixed address.
</details>

### Exercise 2 — synchronous or not? (medium)

A ticket shop has 800 transactions per second. Its copy in another region is asynchronous, with a lag of 0.4 seconds. The manager demands: "No lost orders!" An engineer suggests synchronous replication to a region 90 ms away. Each order also lowers the number of free tickets in *one row per concert*, and a popular concert gets 30 orders per second. What is lost today? What happens after the change? Find two better designs.

<details><summary>Solution</summary>

**Today:** about 800 × 0.4 = 320 transactions in a failover.

**After the change:** the row of the popular concert is locked for at least 90 ms per order, so it allows at most 1 ÷ 0.09 = **11 orders per second**. 30 arrive. The queue grows without end, requests time out, and the concert can't be sold properly.

**Better designs:**

1. **A nearer region.** With 25 ms, one row allows 40 changes per second. That is enough, but with little reserve.
2. **Divide the row.** Ten rows with a tenth of the tickets each: then even 90 ms allow 110 orders per second. At the end, when a part is empty, the program looks in the others.
3. **Separate the promises.** Replicate only the order itself synchronously, as a new row that nobody else locks, and the number of free tickets asynchronously. After a failover, calculate the free tickets again from the orders.

Number 3 combined with number 1 is a strong answer: it protects what is valuable, and nothing else waits.
</details>

### Exercise 3 — merge, avoid or refuse? (medium)

Two regions accept writes independently. Decide for each kind of data how you would store it, and what happens if both regions change it within the same second: (a) likes of a video, (b) a shopping cart, (c) the last hotel room, (d) a user's phone number, (e) the best score in a game, (f) the balance of a gift card.

<details><summary>Solution</summary>

| Data | Store it as | Result of two changes at the same time |
|---|---|---|
| (a) likes | a set of (user, video), and a sum per region | both count; the same user twice counts once |
| (b) cart | a set of entries with their own IDs | both articles are in the cart. A deleted article may come back in rare cases, which is better than a lost one |
| (c) last room | one region decides, or rooms are divided between regions | one guest gets it, the other one gets an honest "no" |
| (d) phone number | home region of the user; otherwise last write wins | the newer one survives, which is what the user wants. Keep the old one in a history, because it may be used for sign-in |
| (e) best score | the maximum | always right: the larger value wins without any clock |
| (f) gift card | one region decides, as a list of bookings | refuse if the region can't be reached; a merge could bring the balance below zero |

The pattern: sets, sums per region and maxima can be merged. Rules such as "not below zero" and "only once" can't.
</details>

### Exercise 4 — how many customers suffer? (medium)

A company has 12 servers. Plan A: 4 cells of 3 servers. Plan B: shuffle sharding with 3 random servers for each customer. A bad customer breaks all of their servers. What share of the other customers loses *all* servers in each plan? In plan B, what share keeps all three servers? What must be true so that the customers in between notice nothing?

<details><summary>Solution</summary>

**Plan A:** all customers of the same cell: 1/4 = **25 %**.

**Plan B:** there are 12 × 11 × 10 ÷ 6 = **220** different groups of three. Only the same group loses everything: 1/220 = **0.45 %**.

Customers who keep all three have a group from the other 9 servers: 9 × 8 × 7 ÷ 6 = 84 groups, so 84/220 = **38 %**.

About 61 % lose one or two of their servers. They notice nothing if (1) the client tries another server after a short timeout, (2) retries are limited, and (3) the remaining servers have enough free capacity. And the bad customer must not be given new servers automatically, otherwise the fault walks through all twelve.
</details>

### Exercise 5 — find the faults (hard)

A company describes its design: "We are active–active in Virginia and Frankfurt. Both regions run at 65 % load. The databases replicate asynchronously in both directions, with last write wins. Stock levels are a column in the product table. If a region fails, a script in our deployment system (Virginia) changes the DNS record, which has a TTL of one day, and starts more servers. Frankfurt also holds the copy of our customers from Brazil and the EU. We have never needed the script." Find at least seven problems and repair each with one sentence.

<details><summary>Solution</summary>

1. **Capacity.** 65 % + 65 % = 130 % for the remaining region. → Run at less than 50 %, or add a third region, or agree which functions are switched off in an emergency.
2. **Starting servers in an emergency** needs the control plane and free machines. → Keep them running.
3. **Stock with last write wins.** Two sales at the same time lower the stock only once, so the shop sells goods that it doesn't have. → One region decides per product, or divide the stock, or store sales as events.
4. **Script in Virginia.** If Virginia fails, the tool that should help fails too. → Run it in both regions, or outside of them.
5. **TTL of one day.** Users go to the dead region for up to 24 hours. → 60 seconds, or a fixed address with a global load balancer.
6. **Changing the DNS record** uses the control plane of the DNS service. → Create both records in advance and let health checks choose.
7. **No fencing.** If only the connection between the regions breaks, both continue, and the histories separate. That is normal in active–active, but then *all* data must be of a kind that can be merged, and stock isn't. → Decide per kind of data.
8. **Location of the data.** Data of EU customers is also replicated to Virginia, because the replication goes in both directions. → Clarify with lawyers, keep a home region per user, and choose a second region inside the same area.
9. **Never tried.** → A switchover every quarter, with measured times.
10. **Lost writes.** Nobody has said how large the lag is or what may be lost. → Measure the maximum and compare it with the promised RPO.

If you can only change three things tomorrow: the TTL, the stock, and a date for the first drill. The drill will find the rest.
</details>

## Recap

- Three reasons lead to a second region: distance, disaster, law. Without one of them, one region with three zones and backups elsewhere is the right answer.
- Five levels of preparation exchange money for RPO and RTO. Plans that must start servers first are the weakest in a large outage.
- A failover is detect + decide + promote + redirect. The decision is often the longest part.
- Asynchronous copies lose *writes per second × lag*. Synchronous copies cost a round trip per write, and a row can't change faster than that. A majority of three regions loses nothing and survives a broken connection.
- A home region per user gives short ways and one writer per row. Rules for everybody, like unique names, need one place that decides.
- Last write wins loses data silently. Avoid conflicts, store data that can be merged, or refuse.
- Residency rules also concern backups, logs, analytics, other companies and people who look at the data.
- Cells, shuffle sharding and static stability keep faults small. An emergency plan should need only the data plane.
- Fence the old region, plan the way back, and practise both.

## Go deeper

- [Disaster recovery options in the cloud (AWS whitepaper)](https://docs.aws.amazon.com/whitepapers/latest/disaster-recovery-workloads-on-aws/disaster-recovery-options-in-the-cloud.html) — the strategies with diagrams, and the difference between control plane and data plane in an emergency.
- [GitHub — October 21 post-incident analysis](https://github.blog/news-insights/company-news/oct21-post-incident-analysis/) — one of the best public reports: what happened, minute by minute, and why they chose to be slow.
- [Workload isolation using shuffle sharding](https://builder.aws.com/content/3F06NpJ8YeoIGP8VHTw4n81pFn8/workload-isolation-using-shuffle-sharding) and [Static stability using Availability Zones](https://builder.aws.com/content/3K9SiqiJ369TGkkGzqPM95BuYWI/static-stability-using-availability-zones) — two short articles of the Amazon Builders' Library.
- [A comprehensive study of Convergent and Commutative Replicated Data Types (2011)](https://inria.hal.science/inria-00555588/document) — the catalogue of CRDTs; the counters and sets are readable without special knowledge.
- [Spanner instance configurations](https://docs.cloud.google.com/spanner/docs/instance-configurations) — how a database places replicas, witnesses and leaders over regions.
- [How Instagram scaled its infrastructure across the ocean](https://opensource.com/article/18/10/instagram-scaled-infrastructure) — home regions for data and a quorum that should not cross the Atlantic.
- [Amazon's report on the event of October 2025](https://aws.amazon.com/message/101925/) — read it as an exercise: which services in other regions had trouble, and why?

**Next:** [02-case-studies · lesson 01 — URL shortener](../02-case-studies/01_url_shortener.md).
