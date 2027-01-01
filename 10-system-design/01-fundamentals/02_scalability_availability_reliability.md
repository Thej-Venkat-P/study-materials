# Scalability, availability and reliability — growing without falling over

**10 · System design › Fundamentals · Lesson 02** · ~90 min · Level: Core · Prerequisites: [lesson 01 — Estimation and latency numbers](01_estimation_and_latency_numbers.md) · updated: 2026-12-26

> **Assignment:** [SD-02 · Keep an exam-results portal alive on results day](../03-assignments/SD-02_scalability_availability_reliability.md).

## What you'll learn

- Choose between **scaling up** and **scaling out**, and say what each costs.
- Make a service **stateless**, and find the places where state hides.
- Calculate the **availability** of components in series and in parallel, and know why real systems reach less.
- Use **SLI, SLO, SLA** and the **error budget** correctly.
- Remove **single points of failure** with redundancy and failover, and size the rest for the loss of a zone.
- Choose a recovery plan from **RPO** and **RTO**.

## Big picture

Think of a small restaurant with one cook. If more guests come, you can hire a faster cook with a bigger stove, or a second cook. If the only cook is ill, the restaurant is closed. And if the cook is there but the soup is salty, the restaurant is open and still fails its guests. Different problems, different names:

| Word | Question | Restaurant | Software |
|---|---|---|---|
| **Scalability** | can it handle more load by adding resources? | a second cook | twice the servers, about twice the requests |
| **Availability** | does it answer when I need it? | open during opening hours | the share of requests that succeed |
| **Reliability** | does it do the right thing over a long time, also when parts fail? | the food is good every day | no double bookings, correct results |
| **Durability** | is stored data still there years later? | the recipe book is not lost | confirmed data survives broken disks |

One does not imply the other. A service can be highly available and return wrong data; a database can be down for an hour without losing a byte.

The running example is **MediBook**, a service for booking doctor's appointments. It receives 40 million requests a day: about 400 per second on average and **1,200 per second at peak**. It starts on one server. By the end of the lesson it survives the loss of a whole data centre.

## 1. Scaling up and scaling out

**Vertical scaling (scaling up)** means a bigger machine: more CPU cores, more memory, faster disks. **Horizontal scaling (scaling out)** means more machines that share the work.

| | Scaling up | Scaling out |
|---|---|---|
| Change to the software | none | work must be divisible, state must move out of the servers |
| Limit | the largest machine you can buy | much higher, but shared parts become the bottleneck |
| When a machine fails | everything stops | the others continue |
| Cost | rises faster than the size at the top end | roughly in steps of one machine, plus the effort to operate many |

Scaling up is not a beginner's mistake. AWS rents a machine with [1,920 virtual CPUs and 32 TiB of memory](https://aws.amazon.com/blogs/aws/new-amazon-ec2-high-memory-u7inh-instance-on-hpe-server-for-large-in-memory-databases/) (announced in December 2024). And Stack Overflow [reported for one day in February 2016](https://nickcraver.com/blog/2016/02/17/stack-overflow-the-architecture-2016-edition/) about 209 million HTTP requests, served by 11 web servers and 4 database servers.

**Scaling out is never perfectly linear.** If a part of the work must pass through one shared place, such as a lock or one database, that part limits everything. **Amdahl's law** puts a number on it: when 5 % of the work cannot be shared, 64 servers give a speed-up of only about 15, not 64. So ask of every design: *what do all servers have in common?* That is the next bottleneck.

The usual order: scale the app servers out from the start, scale the database up, then add read copies, and partition only when the numbers demand it. [Lesson 07](07_replication_partitioning_consistent_hashing.md) of this track covers partitioning; the [databases lesson on replication and sharding](../../02-core-cs/01-databases/15_replication_sharding_and_scaling.md) has the basics.

## 2. Stateless servers: the condition for scaling out

**State** is everything a server remembers between two requests. A server is **stateless** if it keeps nothing that another server would miss. Then any server can answer any request, and you can add, remove or restart servers at any time.

MediBook's first server is full of hidden state. A patient logs in on server 1, the next request goes to server 2, and server 2 says: "Please log in." To fix it, move the state to a place that all servers share:

```mermaid
flowchart TD
    U["Patients"] --> LB["Load balancer"]
    LB --> G
    subgraph G["Any server can answer any request"]
        direction TB
        A1["App server 1"]
        A2["App server 2"]
        A3["App server 3"]
    end
    G --> S[("Session store<br/>e.g. Redis")]
    G --> D[("Database<br/>bookings")]
    G --> O[("Object storage<br/>documents")]
```

*Reading the diagram:* the state did not disappear. It moved into three systems that are built for keeping state.

| Hidden state | What goes wrong with two servers | Where it belongs |
|---|---|---|
| login session in memory | users are logged out at random | a shared session store, or a signed token that the client sends along |
| uploaded files on the local disk | "file not found" on every other request | object storage |
| a counter or a lock in memory | each server counts for itself; limits are exceeded | Redis or the database |
| a scheduled job inside the app | reminders are sent three times | one scheduler, or a job table with a lock |

**The price:** each request now needs a network call for the session, about 0.5 ms, and the session store itself must be available. An alternative is the **sticky session**: the load balancer always sends a user to the same server. When that server dies, its users lose their sessions. [Lesson 03](03_load_balancing_and_proxies.md) comes back to it.

Databases are **stateful** by nature, which makes them the hard part of the rest of this lesson.

## 3. Availability in numbers

Availability is the share of time in which the service works, or, better for busy services, the share of requests that succeed. People speak of "nines":

| Availability | Name | Downtime per year | Downtime per 30 days |
|---|---|---|---|
| 99 % | two nines | 3.65 days | 7.2 hours |
| 99.9 % | three nines | 8.8 hours | 43 minutes |
| 99.95 % | | 4.4 hours | 22 minutes |
| 99.99 % | four nines | 53 minutes | 4.3 minutes |
| 99.999 % | five nines | 5.3 minutes | 26 seconds |

Read the last column with a human in mind. In 43 minutes a person can still be woken up and repair something, once a month. In 4.3 minutes only an automatic reaction is fast enough.

A second view on the same number: *availability = time between failures ÷ (time between failures + time to repair)*. A server that fails once in 30 days and needs one hour to repair reaches 99.86 %. If the repair takes 5 minutes, it reaches 99.99 %. **Repairing faster is often cheaper than failing less.**

### In series and in parallel

**In series:** a request needs A *and* B. Multiply the availabilities. **In parallel:** A *or* B is enough. Multiply the *un*availabilities.

```text
series:    A and B      =  a × b
parallel:  A or B       =  1 − (1 − a) × (1 − b)
```

MediBook today has one app server (99 %) and one database (99.5 %), and a booking needs both:

```text
0.99 × 0.995 = 0.985  →  98.5 %, about 5.5 days of downtime per year
```

Two rules follow. **A chain is weaker than its weakest part.** And **every further dependency costs availability**: five services with 99.9 % each, all needed for one request, give 99.5 %. For this reason engineers at Google recommend that a critical dependency offers [one nine more than the service itself](https://sre.google/static/pdf/calculus_of.pdf).

Now add redundancy. Two app servers of 99 %, of which one is enough:

```text
1 − (0.01 × 0.01) = 0.9999  →  99.99 %
```

But is one enough? At peak MediBook receives 1,200 requests per second, and one server should carry about 600 ([lesson 01](01_estimation_and_latency_numbers.md): 1,000 at 60 % utilisation). So **two** servers must survive. With three servers, "at least 2 of 3" gives 99.97 %, and with six servers "at least 4 of 6" gives 99.998 %. Always ask how many must *remain*, not how many you have.

The new chain, with a load balancer of 99.99 % and a database with automatic failover of 99.95 %:

```mermaid
flowchart LR
    LB["Load balancer<br/>99.99 %"] --> G
    subgraph G["2 of 3 are enough: 99.97 %"]
        A1["App 1<br/>99 %"]
        A2["App 2<br/>99 %"]
        A3["App 3<br/>99 %"]
    end
    G --> D[("Database pair<br/>99.95 %")]
```

*Reading the diagram:* three blocks in series, the middle one with parallel servers inside. 0.9999 × 0.9997 × 0.9995 = **99.91 %**, about 39 minutes per month instead of 11 hours. The database is now the weakest part, so more app servers would hardly help.

### Why reality is worse

The parallel formula assumes that failures are **independent**. Often they are not:

- The same software bug crashes all servers at the same time. So does the same wrong configuration, the same expired certificate, the same full disk.
- Two servers in the same rack share one power supply and one network switch.
- When one server fails, the others receive its load and fail as well (a **cascading failure**).
- A whole region can have a problem. On 19 and 20 October 2025, an error in the automatic DNS management of one AWS database service disturbed many services in the region us-east-1 for more than 14 hours ([AWS report](https://aws.amazon.com/message/101925/)). Servers in three data centres of that region did not protect you.

And most failures are not broken hardware. Google's reliability engineers found that [about 70 % of outages come from changes](https://sre.google/sre-book/introduction/) to a running system. Redundant servers do not help against a bad release on all of them. Releasing step by step and rolling back quickly does ([CI/CD lesson](../../02-core-cs/04-software-engineering/09_ci_cd_and_devops.md)).

So use the formula to **compare designs** and to find the weakest part. Do not promise its result to anybody.

**Take parts out of the chain.** MediBook sends an SMS after each booking through a provider with 99.5 %. If the booking waits for the SMS, the chain drops from 99.91 % to 99.41 %. If the app stores "SMS to be sent" and a background worker sends it later, the provider is no longer in the chain. This idea, called **asynchronous processing**, is often the cheapest nine you can get ([lesson 09](09_message_queues_and_streaming.md)).

## 4. SLI, SLO, SLA and the error budget

These four terms turn "it should be reliable" into something a team can work with:

| Term | Meaning | MediBook |
|---|---|---|
| **SLI**, service level *indicator* | what we measure | share of booking requests answered without a server error within 500 ms |
| **SLO**, service level *objective* | our own target for it | 99.9 % over 30 days |
| **SLA**, service level *agreement* | the contract with customers, with consequences | 99.5 % per month, otherwise 10 % of the fee back |
| **Error budget** | what the SLO allows to go wrong | 0.1 % of the requests |

MediBook handles 1.2 billion requests in 30 days, so the budget is **1.2 million failed or slow requests**. The budget is there to be used. While it lasts, the team releases new functions quickly. When it is nearly used up, stability work comes first.

Points that interviewers like to hear:

- **The SLA is weaker than the SLO.** You want to notice a problem before you have to pay for it.
- **Measure where the user is.** A server that is unreachable reports no errors. Count at the load balancer or in the client.
- **100 % is the wrong target.** Each additional nine costs far more than the previous one, and users with a mobile connection of 99.9 % cannot notice the difference.
- **An SLA is a promise to pay, not a measurement.** For Amazon EC2 the [agreement](https://aws.amazon.com/compute/sla/) names 99.5 % for a single machine and 99.99 % for a region in which you use at least two zones (as of December 2026). If it is missed, you get a credit on the bill, not your lost customers.
- **Durability has its own number.** Amazon S3 is [designed for 99.999999999 %](https://docs.aws.amazon.com/AmazonS3/latest/userguide/DataDurability.html) (eleven nines) durability but 99.99 % availability.

How to measure and how to raise an alarm is the subject of [lesson 13](13_observability.md).

## 5. Redundancy and failover

A **single point of failure (SPOF)** is a part whose failure stops the whole system. To find them, walk along the path of one request and ask at each box: "What if this is gone?" Then ask the same about things that are not on the drawing: the DNS provider, the certificate, the one person who knows the password.

**Redundancy** means more than one of each important part. There are two ways to use the extra parts:

| | **Active–active** | **Active–passive** |
|---|---|---|
| Who works? | all copies share the load | one works, the other waits |
| When one fails | the rest continue at once; they must have free capacity | the standby takes over (**failover**), with a short interruption |
| Difficulty | easy without state; with state, two copies may accept conflicting writes | detecting the failure, and making sure that only one copy is active |
| Typical | app servers, load balancers | relational databases |

### What happens during a database failover

```mermaid
sequenceDiagram
    participant A as App servers
    participant P as Primary
    participant S as Standby
    participant W as Monitor
    P->>S: every change is copied
    Note over P: 10:00:00 primary dies
    A--xP: writes fail
    W--xP: no answer, three checks in a row
    Note over W: 10:00:30 declared dead
    W->>P: fence off, so that it cannot come back as primary
    W->>S: promote to primary
    Note over S: 10:01:30 finishes recovery
    A->>S: reconnect to the new address, retry
```

*Reading the diagram:* the interruption has three parts: **detect** (30 s), **promote** (60 s) and **reconnect**. For the managed databases of Amazon RDS with a standby in a second zone, the documentation gives [typically 60–120 seconds](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/Concepts.MultiAZ.Failover.html). Four such events in a year cost 8 minutes. That alone rules out five nines, and it is no problem for 99.9 %.

Three details decide whether it works:

- **How eager is the detection?** If one missed answer is enough, a short network problem causes an unnecessary failover. If ten are needed, users wait.
- **Split brain.** The old primary may be alive but unreachable. If both accept writes, two patients get the same appointment. So the old one must be **fenced off** first, and the decision to promote needs a majority of several observers ([lesson 08](08_consistency_cap_and_consensus.md)).
- **What did the standby know?** With **synchronous** replication the primary confirms a write only when the standby has it: nothing is lost, but each write waits for the second machine. With **asynchronous** replication the write is faster, and the last moments can be lost.

### Capacity for the bad day

Cloud regions consist of **availability zones**: separate data centres, close enough for fast connections, far enough apart not to share a fire. If MediBook needs 2 servers at peak and runs 2 in one zone and 2 in another, it can lose a zone. The general rule: with *z* zones, provide *z ÷ (z − 1)* times the capacity you need.

Two zones need 2 × (100 % extra), three zones 1.5 × (50 %), four zones 1.33 ×. That is one reason why three zones are popular.

The extra servers must **run already**. When a zone fails, thousands of other customers want new servers too, and the system that starts them may be part of the outage. A design that survives without having to change anything is called [statically stable](https://aws.amazon.com/builders-library/static-stability-using-availability-zones/).

## 6. When it really goes wrong: RPO and RTO

Redundancy covers the failure of parts. **Disaster recovery** covers the rest: a lost region, a deleted table, stolen access. Two numbers describe what the business can bear:

```mermaid
flowchart LR
    B["12:00<br/>last safe copy"] -->|"RPO: data that is lost"| X["12:15<br/>disaster"]
    X -->|"RTO: time without service"| R["13:15<br/>service is back"]
```

- **RPO, recovery point objective:** how much data may be lost, measured in time. Here 15 minutes. It decides **how often you copy**.
- **RTO, recovery time objective:** how long the service may be gone. Here one hour. It decides **how much is prepared and running**.

The [AWS whitepaper on disaster recovery](https://docs.aws.amazon.com/whitepapers/latest/disaster-recovery-workloads-on-aws/disaster-recovery-options-in-the-cloud.html) describes four strategies. The times are typical magnitudes:

| Strategy | What waits in the second region | RPO | RTO | Cost |
|---|---|---|---|---|
| **Backup and restore** | only copies of the data | hours | hours to a day | low |
| **Pilot light** | a live copy of the data; servers prepared but off | minutes | tens of minutes | moderate |
| **Warm standby** | a small but complete running system | seconds to minutes | minutes | high |
| **Active–active** | a full system that serves users | near zero | near zero | highest, and the data design becomes hard |

**Replication is not a backup.** If somebody deletes a table by mistake, the deletion is copied to all replicas within a second. You also need copies from *earlier* moments, stored where the same mistake or attacker cannot reach them. And a backup that was never restored is only a hope: rehearse it, and measure how long it takes.

*Decision for MediBook:* a synchronous standby in a second zone (RPO 0, RTO about two minutes for the loss of a zone), plus backups and the database log shipped to another region every 5 minutes (RPO 5 minutes, RTO a few hours for the loss of the region). A second active region would double the cost to avoid a rare event. For an emergency call centre the answer would be different. [Lesson 20](20_multi_region_systems.md) continues here: five levels of preparation, home regions, and a failover that was practised.

## Visualize it

MediBook at the end of the lesson. Compare it with the single server at the start: each addition answers one question of the form "what if this is gone?".

```mermaid
flowchart TD
    U["Patients"] --> LB["Load balancer<br/>present in all zones"]
    LB --> A2["Zone 2<br/>2 app servers"]
    LB --> A1["Zone 1<br/>2 app servers"]
    LB --> A3["Zone 3<br/>2 app servers"]
    A2 --> P
    A1 --> P[("Zone 1<br/>primary database")]
    A3 --> P
    P -. "synchronous copy" .-> S[("Zone 2<br/>standby database")]
    P -. "log every 5 min" .-> B[("Other region<br/>backups")]
```

*Reading the diagram:* after the loss of a zone the remaining four app servers still carry 2,400 requests per second at 60 % utilisation, twice our peak. Two per zone also let us update one while the other works. The session store is left out here; it needs a copy in a second zone as well.

## Common mistakes

- **Counting servers instead of survivors.** Two servers that are both needed are *less* available than one. → Ask how many must remain at peak load.
- **Forgetting the redundant part's own redundancy.** The session store or the load balancer becomes the new SPOF. → Walk along the request path again after each change.
- **Waiting for things that could happen later.** SMS or statistics in the middle of a booking lower its availability. → Store the wish, do the work in the background.
- **Relying on automatic scaling when a zone fails.** New servers need minutes and may not be available. → Keep the capacity for one lost zone running.
- **Taking replication for a backup.** Errors are replicated too. → Keep older copies elsewhere and rehearse the restore.
- **Demanding 99.999 % by reflex.** It forbids even one manual action per year. → Derive the target from the damage that a minute of downtime causes.

## Interview corner

**Q1. When do you scale up, and when do you scale out?**

<details><summary>Answer</summary>

I scale out stateless parts such as app servers, because it is simple and brings redundancy. A relational database I scale up first: that keeps transactions simple. Then I add read copies and a cache, and I partition only when writes or data outgrow the largest reasonable machine. Even if one machine is big enough, I run a second one for availability.
</details>

**Q2. Two servers have 99 % availability each. Is the pair 99.99 % available?**

<details><summary>Answer</summary>

Only if one server alone can carry the peak load, the failures are independent, and the switch is immediate. In practice both run the same release and configuration, may share a zone, and detection takes some seconds. I use the calculation to compare designs; for the real number I look at measurements.
</details>

**Q3. A customer demands 99.99 %. What do you ask, and what does it mean for the design?**

<details><summary>Answer</summary>

I ask what is measured (all requests or the critical ones, planned maintenance included?) and what an outage costs. 99.99 % means 4.3 minutes per month, so no failure may wait for a human: at least two zones with enough free capacity, automatic database failover, releases in small steps with automatic rollback, no planned downtime. All critical dependencies need about 99.999 % or must be taken out of the request path. If only the booking is critical, I would promise 99.99 % for it and less for the statistics page.
</details>

**Q4. Explain RPO and RTO, and how they influence replication.**

<details><summary>Answer</summary>

RPO is the maximum loss of data, expressed as time. RTO is the maximum time until the service works again. An RPO of zero requires synchronous replication, so every write waits for a second copy. Inside a region that costs about a millisecond; between continents about 150 ms per write, which is why far regions are usually copied asynchronously with an RPO of seconds. The RTO decides how much runs in advance: a promoted standby takes minutes, a restore from backup takes hours.
</details>

**Q5. How do you find single points of failure in a design?**

<details><summary>Answer</summary>

I follow one request from the client to the data and ask at each box and each arrow: "What if this is gone, slow, or wrong?" Then I look at what the redundant copies have in common: zone, release, configuration, certificate, DNS, session store. For each finding I name the consequence, how likely it is, and what the repair costs, and I start with the likely, severe and cheap ones.
</details>

## Exercises

### Exercise 1 — nines (easy)

(a) How many minutes of downtime does 99.95 % allow in 30 days? (b) A page needs four services with 99.9 % each. What is its availability, and how many hours of downtime per year is that? (c) One of the four is replaced by two parallel copies of 99.9 %. What is the availability now?

<details><summary>Solution</summary>

- **(a)** 30 days = 43,200 minutes; 0.05 % of it = **21.6 minutes**.
- **(b)** 0.999⁴ = 0.9960 → **99.6 %**, about **35 hours** per year.
- **(c)** The pair has 1 − 0.001² = 99.9999 %. The chain: 0.999³ × 0.999999 = **99.70 %**, about 26 hours. Doubling one part removes only its own share.
</details>

### Exercise 2 — find the single points of failure (medium)

A shop runs three app servers in one zone behind one self-managed load balancer. Sessions are in one Redis node. The database has a standby **in the same rack**. Images are on the disk of app server 1 and are copied to the others every hour. The certificate is renewed by hand once a year. List the single points of failure and the hidden state, and order the repairs.

<details><summary>Solution</summary>

| Problem | Consequence | Repair |
|---|---|---|
| one load balancer | total outage | a managed balancer or a pair with automatic takeover |
| primary and standby in one rack | one power supply stops both | standby in another zone |
| one zone | total outage if it fails | spread the app servers over at least two zones, with capacity for a loss |
| one Redis node for sessions | everybody is logged out, or no login at all | a replica with automatic failover, or signed tokens |
| images on server 1 | new images are missing for up to an hour, or lost with the disk | object storage |
| certificate by hand | total outage on a date you already know | automatic renewal and an alarm 30 days before |

A sensible order: certificate (minutes of work, total outage), load balancer, database standby, then images and Redis, then the second zone completely.
</details>

### Exercise 3 — where is the next nine? (medium)

A payment page depends on: load balancer 99.99 %, app servers 99.99 %, database 99.95 %, an external fraud check 99.5 %. All are in series. (a) Calculate the availability. (b) You have the budget for one improvement: a better database (99.99 %), or a change so that the page works without the fraud check when it is down. Which one do you choose, and what is the risk?

<details><summary>Solution</summary>

- **(a)** 0.9999 × 0.9999 × 0.9995 × 0.995 = **99.43 %**, about 4.1 hours per month.
- **Better database:** 0.9999³ × 0.995 = **99.47 %**. Hardly visible.
- **Fraud check optional:** 0.9999 × 0.9999 × 0.9995 = **99.93 %**, about 30 minutes per month. This is the clear choice: always improve the weakest part first.
- **The risk:** during an outage of the fraud check, fraudulent payments may pass. Limit it: without a check accept only small amounts and known customers, and check the rest later. That is a decision for the business, so ask.
</details>

### Exercise 4 — three systems, three recovery plans (hard)

Choose RPO, RTO and a strategy for (a) the internal lunch menu, (b) an online shop with 2 million € of sales per day, (c) the ledger of a bank. Explain where you would *not* spend money.

<details><summary>Solution</summary>

| | RPO | RTO | Strategy |
|---|---|---|---|
| **(a) Lunch menu** | 1 day | 1 day | nightly backup, restore by hand. Everything more is waste. |
| **(b) Shop** | orders: about zero; clicks and shopping carts: minutes | 15–30 minutes for a region | several zones with a synchronous standby; warm standby in a second region with asynchronous copies |
| **(c) Ledger** | zero | minutes | synchronous copies in at least three locations with majority decisions, plus backups that cannot be changed |

- For **(b)**: one hour of downtime costs about 2 M ÷ 24 ≈ 83,000 € on average, and more in the evening. That justifies a warm standby, but probably not a completely active second region with its conflicting writes.
- For **(c)** correctness comes first: the bank should rather stop transfers for some minutes than continue with two diverging ledgers.
- In (b) the data is split by value: losing five minutes of clicks is harmless, losing five minutes of orders is not.
</details>

## Recap

- Scalability is about growth, availability about answering now, reliability about doing it right over time, durability about keeping data.
- Scale stateless parts out and databases up first. Statelessness means moving state to a shared, redundant place.
- In series, multiply availabilities; in parallel, multiply unavailabilities. Count survivors at peak load, and remember that failures are often not independent.
- SLI is the measurement, SLO the target, SLA the contract. The error budget says how much risk is left for changes.
- Failover = detect + promote + reconnect, usually one or two minutes for a database. Fence off the old primary.
- With *z* zones, run *z ÷ (z − 1)* times the needed capacity, in advance.
- RPO decides how often you copy, RTO how much is running already. Replication is not a backup.

## Go deeper

- [Google SRE book — embracing risk](https://sre.google/sre-book/embracing-risk/) — why 100 % is the wrong target, and how error budgets settle arguments.
- [The Calculus of Service Availability (Google)](https://sre.google/static/pdf/calculus_of.pdf) — dependencies, the rule of the extra nine, and ways to reduce the damage of a failure.
- [AWS Builders' Library — static stability using Availability Zones](https://aws.amazon.com/builders-library/static-stability-using-availability-zones/) — how large services survive the loss of a zone without doing anything.
- [The Twelve-Factor App — processes](https://12factor.net/processes) — a short, classic statement of the stateless rule.
- [AWS — summary of the DynamoDB disruption in October 2025](https://aws.amazon.com/message/101925/) — an instructive report: how one empty DNS record spread through a region.

**Next:** [lesson 03 — Load balancing and proxies](03_load_balancing_and_proxies.md).
