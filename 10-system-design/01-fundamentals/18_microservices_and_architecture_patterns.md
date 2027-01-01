# Microservices and architecture patterns — how to cut a system, and when not to

**10 · System design › Fundamentals · Lesson 18** · ~75 min · Level: Core · Prerequisites: [message queues](09_message_queues_and_streaming.md), [API design](10_api_design.md), [consistency](08_consistency_cap_and_consensus.md), [resilience patterns](12_resilience_patterns.md) · updated: 2026-12-26

> **Assignment:** [SD-18 · Splitting the monolith of a travel-booking site](../03-assignments/SD-18_microservices_and_architecture_patterns.md).

## What you'll learn

- Compare **monolith, modular monolith and microservices** with their real costs.
- Find service boundaries that hold, and recognise a **distributed monolith**.
- Give data one owner, and still show data from many services on one page.
- Place service discovery, API gateway, **BFF**, sidecar and service mesh.
- Design a **saga** in both styles, with its failure cases.
- Explain **CQRS** and **event sourcing**, and why most systems need neither.
- Replace an old system step by step with a **strangler fig**, and say when *not* to split.

## Big picture

One restaurant has one kitchen. The cooks share the stove, talk across the table, and serve a complete menu quickly. But if the oven is rebuilt, everybody waits. A food court has ten small kitchens. Each one changes its menu when it likes, and a fire in one does not close the others. But a family that wants food from three of them has to walk, pay three times and wait for the slowest.

Software has the same choice. Our running example is an **online bookshop** with a catalogue, search, cart, checkout, payment, warehouse and reviews. **60 engineers in 6 teams** work on it, and it serves 3,000 requests per second at peak.

**The most important sentence of this lesson:** microservices mainly solve a problem of *people*, not of computers. They let many teams change and release their parts independently. The load is rarely the reason: with about 1,000 requests per second per app server, our bookshop needs three servers, plus reserve. A monolith can do that easily, because you can run many copies of it.

The price is that you turn one program into a **distributed system**, with everything the last lessons were about: networks that fail, late messages, and data that is not in one place.

## 1. Three shapes

```mermaid
flowchart TB
    subgraph MS["Microservices: two programs"]
        direction TB
        A2["Service A"] --> AD2[("Database<br/>A")]
        A2 -->|"network call"| B2["Service B"]
        B2 --> BD2[("Database<br/>B")]
    end
    subgraph MM["Modular monolith: one program"]
        direction TB
        A1["Module A"] --> AD[("Tables<br/>of A")]
        A1 -->|"function call"| B1["Module B"]
        B1 --> BD[("Tables<br/>of B")]
    end
    subgraph M["Monolith"]
        direction TB
        M1["All code in one program<br/>everything calls everything"] --> MD[("One<br/>database")]
    end
```

*Reading the diagram:* the monolith has no borders at all. The modular monolith has borders, but it is built and released as one program. With microservices every part is a program of its own, with its own release and its own data.

| | Monolith | **Modular monolith** | Microservices |
|---|---|---|---|
| release | all together | all together | each service alone |
| call between parts | function call | function call through a defined interface | network, about 0.5 ms, may fail |
| transaction over two parts | simple | simple, but better avoided | not available, needs a saga |
| scaling | copies of the whole | copies of the whole | each part alone |
| one part crashes | everything is affected | everything is affected | the others *can* continue |
| what you need around it | one pipeline, one dashboard | the same | pipeline, monitoring, alerts and on-call duty *per service*, plus tracing |

Three costs of microservices with numbers:

- **Latency.** A network round trip in the data centre takes about 0.5 ms, a memory access about 100 ns: a factor of 5,000. One call does not matter, but a page that makes 40 calls one after the other waits 20 ms for the network alone.
- **Availability.** If a page needs six services and each works 99.9 % of the time, the page works 0.999⁶ = 99.4 % of the time. That is 52 hours of downtime per year instead of 9. You need timeouts, fallbacks and optional parts to get this back.
- **Fixed work.** Every service needs updates, security patches, dashboards and somebody who answers at night. This work grows with the number of services, not with the number of users.

Real examples exist in both directions. Shopify [described in 2019](https://shopify.engineering/deconstructing-monolith-designing-software-maximizes-developer-productivity) how more than a thousand developers had worked on one application, and why it chose modules with enforced borders instead of services. Segment merged [more than 140 services into one](https://twilio.com/en-us/blog/developers/best-practices/goodbye-microservices) in 2018, because three engineers spent most of their time keeping them alive. And one team at Prime Video reduced the cost of its monitoring tool [by over 90 %](https://www.infoq.com/news/2023/05/prime-ec2-ecs-saves-costs/) when it put the distributed steps into one process (2023). That was one internal tool; it does not mean that Prime Video as a whole left microservices.

**Default:** start with a *modular* monolith. Martin Fowler [observed in 2015](https://martinfowler.com/bliki/MonolithFirst.html) that almost all successful microservice systems began as a monolith that became too big. You learn where the borders are, while moving a border is still cheap.

## 2. Where to cut

A good service has **high cohesion** (things that change together are together) and **low coupling** (it can change without the others). In practice, cut along **business capabilities**: catalogue, orders, payment, warehouse. Do not cut along technical layers. With a "database service" and a "logic service", every new feature changes both.

The useful idea behind this comes from domain-driven design and is called a **bounded context**: an area in which a word has exactly one meaning. "Book" means title, author and cover for the catalogue. For the warehouse it means weight, shelf and number of copies. For the accountants it is a price with a tax rate. If you force all this into one common `Book` table or class, every team has to coordinate every change. Let each context have its own small `Book`, connected by the ISBN.

Test a planned border with four questions:

1. **Change:** do typical features touch only one side? Look at the last 50 changes in the version history.
2. **Data:** can you name one owner for each table?
3. **Transaction:** is there a rule that must hold *immediately* across the border? "Never sell more copies than we have" should lie within one service.
4. **Team:** can one team own it completely? One team may own several services, but one service should not have several teams.

The last question is known as **Conway's law**: systems get the structure of the organisation that builds them. [Conway wrote this](https://www.melconway.com/Home/Committees_Paper.html) in 1968. So plan teams and services together.

**The distributed monolith** is the worst result: all the costs, none of the benefits. You recognise it when several services must be released together, when they share database tables, or when one click causes long chains of calls. Uber met this at a large scale. With about 2,200 critical services, engineers sometimes had to look through [about 50 services of 12 teams](https://www.uber.com/us/en/blog/microservice-architecture/) to find the cause of one problem. Its answer in 2020 was to group them into 70 domains, each with one gateway as its door.

## 3. Data: one owner, many readers

**The rule:** each piece of data belongs to one service, and all others get it only through this service, never from its tables ("database per service"). Otherwise the owner cannot change a column without breaking strangers. Several services may use the same database *server* with separate schemas; what counts is who has access.

But the page "my orders" shows the order (orders), the titles and covers (catalogue), the parcel status (warehouse) and an invoice (payment). Three ways:

| Way | How | Good | Bad |
|---|---|---|---|
| **ask at runtime** (API composition) | one component calls all four services and joins the answers | always fresh, simple | as slow as the slowest, fails if one fails |
| **keep a copy** | orders listens to events such as "title changed" and stores what it needs | fast, works while others are down | copies are a little old; extra code and storage |
| **write it down** | the order stores title and price *at the time of purchase* | correct for ever | only for facts that must not change |

The third row is often forgotten. An invoice must show the price of that day, not today's. This is not a copy but a fact of its own.

*Decision for the bookshop:* order lines contain title and price (row 3), the parcel status is asked at runtime with a fallback ("status not available at the moment"), and covers come from the CDN.

## 4. How services talk

| | **Synchronous** (REST, gRPC) | **Asynchronous** (queue, event log) |
|---|---|---|
| the caller | waits for the answer | continues at once |
| if the other side is down | the caller has an error now | the message waits |
| delays | add up along the chain | do not matter to the user |
| finding errors | one trace, one stack of calls | harder: "who should have received this?" |
| use it for | questions: "what is the price?" | facts: "order 77 was paid" |

A rule of thumb: **ask synchronously, inform asynchronously.** The checkout must know now whether the card was accepted. The warehouse, the bonus points and the confirmation mail may follow a few seconds later.

Synchronous chains are the most frequent cause of large failures: A waits for B, B for C, C is slow, and soon all threads of A are waiting. So every call has a timeout, retries are limited, and optional parts have a fallback ([lesson 12](12_resilience_patterns.md)). Events have their own rules: at-least-once delivery, idempotent consumers and an outbox ([lesson 09](09_message_queues_and_streaming.md)).

In both cases the message is a **contract**. You cannot release both sides at the same second, so old and new versions run at the same time. Add fields, never rename or remove them while somebody uses them, and let consumers ignore what they do not know.

## 5. The plumbing

```mermaid
flowchart TD
    W["Web shop"] --> BW["BFF for web"]
    P["Mobile app"] --> BM["BFF for mobile"]
    X["Partner shops"] --> G["API gateway<br/>keys and limits"]
    BW --> C["Catalogue"]
    BW --> O["Orders"]
    BM --> C
    BM --> O
    G --> C
    O --> Y["Payment"]
    R["Service registry"] -. "who is healthy?" .-> BW
    R -. "who is healthy?" .-> O
```

*Reading the diagram:* solid arrows are requests, dashed arrows are the answer to "where do I find it?".

- **Service discovery.** Instances come and go, so addresses cannot be written into a file. Each instance is registered in a **service registry**, and a health check removes the dead ones. Either the caller asks the registry and chooses an instance (*client-side*), or it sends the request to a fixed name behind which a load balancer does the work (*server-side*). In Kubernetes you get the second kind for free: a service has a [stable DNS name](https://kubernetes.io/docs/concepts/services-networking/dns-pod-service/), such as `payment`.
- **API gateway.** One entrance for clients: TLS, login check, rate limits, routing ([networking lesson](../../02-core-cs/03-networking/10_networking_in_the_cloud.md)). Keep business rules out of it, or it becomes the new monolith that every team has to change.
- **Backend for frontend (BFF).** The mobile app needs small answers and few calls, the web shop shows more. One API for all becomes a compromise that nobody likes. A [BFF](https://samnewman.io/patterns/architectural/bff/) is a small backend for *one* user interface, owned by the team that builds this interface. It collects data from the services and cuts it to size. The price is some duplicate code.
- **Sidecar and service mesh.** Timeouts, retries, encryption and metrics are needed by every service, in every language. A **sidecar** is a helper process next to each instance that does this for it. A **service mesh** is the network of these proxies with a central control. It costs latency, processor time and people who understand it. Istio, a common mesh, also has a mode without sidecars, which became [generally available in November 2024](https://istio.io/blog/2024/ambient-reaches-ga/).

| Number of services | What is usually enough |
|---|---|
| 1 to 5 | load balancer, DNS names, a shared library for timeouts and logs |
| 5 to 30 | plus a gateway, central logs and traces, templates for new services |
| many, in several languages, with a platform team | now a service mesh can pay off |

The limits are rough experience values, not a law.

## 6. Sagas: one business action, several services

A checkout reserves the books (warehouse), charges the card (payment) and creates a parcel (shipping). In a monolith one database transaction covers the first and the last step. Across services there is no such transaction. [Lesson 08](08_consistency_cap_and_consensus.md) shows why two-phase commit is not the answer here. A **saga** is a chain of local transactions. If a step fails, **compensating** steps undo the earlier ones.

**Style 1: orchestration.** One component, here the order service, gives the commands and remembers the state:

```mermaid
sequenceDiagram
    participant O as Order service
    participant W as Warehouse
    participant P as Payment
    Note over O: order 77 is PENDING
    O->>W: reserve 2 books for order 77
    W-->>O: reserved
    O->>P: charge 38 euros for order 77
    P-->>O: declined
    O->>W: release the books of order 77
    W-->>O: released
    Note over O: order 77 is REJECTED
```

**Style 2: choreography.** Nobody gives commands. Each service listens to events and reacts:

```mermaid
flowchart LR
    O["Order service"] -->|"OrderPlaced"| W["Warehouse"]
    W -->|"BooksReserved"| P["Payment"]
    P -->|"PaymentAccepted"| S["Shipping"]
    P -. "PaymentDeclined" .-> W
    P -. "PaymentDeclined" .-> O
```

| | Orchestration | Choreography |
|---|---|---|
| "where is order 77?" | one look at the orchestrator | collect events from all services |
| a new step | change the orchestrator | often only a new listener |
| danger | too much logic moves into one place | nobody knows the whole process; cycles |
| good for | four or more steps, money, many failure cases | two or three simple steps, notifications |

*Decision for checkout:* orchestration, because someone must be able to answer customers. The bonus points and the mail simply listen to "order accepted".

**What makes sagas difficult:**

- **A saga has no isolation.** While order 77 is running, others see its half-finished state. So make it visible and harmless: the order is `PENDING`, the books are *reserved*, not sold. A reservation ends by itself after, say, 15 minutes. ([Case study 18](../02-case-studies/18_online_shop_and_flash_sales.md), section 6.5, designs such a checkout completely.)
- **Compensation is not "undo".** A refund appears on the statement, and a sent mail stays sent. So the order of the steps matters: first the steps that can be compensated (reserve), then the step that decides (charge), and last the steps that will surely succeed if you repeat them (create the parcel, send the mail).
- **"No answer" is not "failed".** If the payment service does not answer, the card may have been charged. Ask again with the same **idempotency key** until you know. Each step and each compensation must be repeatable without harm.
- **The orchestrator can crash too.** It writes its state to the database *before* each command, and after a restart it continues with all orders that are not finished. Workflow engines such as Temporal or AWS Step Functions do this part for you.

## 7. CQRS and event sourcing

Two patterns that are often named together, although each works without the other.

**CQRS** (command query responsibility segregation) means: one model for writing, another one for reading. In the bookshop, orders are written to normalised tables with strict rules. The page "my orders" reads from a separate table in which each row is already complete: title, status, parcel, amount. Events keep it up to date. You know the idea from other lessons: a search index is a read model too. The benefit is fast reading, and each side can scale alone. The price is a second model, a pipeline and a short delay: after a click the user may see the old state. Fowler's advice is clear: for most systems CQRS [adds risky complexity](https://martinfowler.com/bliki/CQRS.html). Use it for single hot spots, not as the style of the whole system.

**Event sourcing** changes *what* you store. Normally a row holds the current state, and each change overwrites the old value. With event sourcing you store the changes, and the state is their sum. A bonus-points account as an example:

| No. | Event | Balance, calculated |
|---|---|---|
| 1 | PointsEarned 120 (order 71) | 120 |
| 2 | PointsEarned 80 (order 77) | 200 |
| 3 | PointsSpent 150 (voucher) | 50 |
| 4 | PointsCorrected −80 (order 77 returned) | **−30** |

A table with the balance would only say −30. The list says *why*, and it can answer questions that nobody had asked before: "what was the balance on 1 March?" Banks have worked in this way for centuries: a ledger is never erased, only corrected by a new line.

| Good | Bad |
|---|---|
| complete history, ideal for money and audits | a new way of thinking for the team |
| new read models can be built from old events | old events stay for ever, so every old format must be understood for ever |
| errors can be found by replaying | long histories need **snapshots** (a stored balance every 1,000 events) |
| | deleting personal data on request is difficult: keep it outside the events, or encrypt it and delete the key |

*Decision for the bookshop:* event sourcing for the points account, where history *is* the product. Ordinary tables for everything else.

## 8. The strangler fig, and when not to split

Rewriting a large system from zero and switching on one day fails often: for years you pay for two systems, and the old one keeps changing. The **strangler fig** is a plant that grows around a tree until it stands alone. Martin Fowler gave its name to [the gradual way](https://martinfowler.com/bliki/StranglerFigApplication.html): the new system grows around the old one, part by part.

```mermaid
flowchart TD
    U["Users"] --> F["Routing layer"]
    F -->|"reviews"| R["New reviews service"]
    F -->|"everything else"| M["Monolith"]
    R --> RD[("Reviews data")]
    M --> MD[("Old database")]
    MD -. "copy changes until the switch" .-> RD
```

1. Put a **routing layer** in front that at first sends everything to the monolith.
2. Give the part a clean interface *inside* the monolith. This step is often the largest.
3. Build the new service, copy the old data, and keep it in sync (change data capture).
4. Send **reads** to it: 1 %, 10 %, 100 %, and compare the answers.
5. Move the **writes**. From this moment the new service owns the data.
6. **Delete** the old code and the old tables. If you leave this out, you have two systems for ever.

Until step 5 you can go back with one configuration change. Begin with a part that is useful and not dangerous. Reviews are a good first choice, checkout a bad one.

**When not to split:**

- The team is small. Below about ten engineers, coordination is a conversation, not a problem.
- The product is new, and the borders still move every month.
- The real problem is something else: missing tests, slow releases, a missing index. A distributed system makes each of these worse. If a monolith cannot be released daily, fix the release process first.
- Nobody can run it: no automatic deployment, no central logs and traces, no on-call duty.

## Visualize it

A decision path for *one* part of the system. Notice how many ways lead back to the module:

```mermaid
flowchart TD
    A["Part X causes trouble"] --> B{"Clear border and<br/>one data owner?"}
    B -->|"no"| M1["First make it a module"]
    B -->|"yes"| C{"Needs its own releases,<br/>scaling or security?"}
    C -->|"no"| M2["Keep it as a module"]
    C -->|"yes"| D{"Pipeline, tracing<br/>and on-call ready?"}
    D -->|"no"| P["Build the platform first"]
    D -->|"yes"| S["Extract it with<br/>a strangler fig"]
```

*Reading the diagram:* the question "is it modern?" does not appear. A service is the answer only if the border is clear, *and* there is a concrete need, *and* you can operate it.

## Common mistakes

- **Microservices because of the load.** A stateless monolith scales with copies. → Name the part that needs *different* scaling, with numbers.
- **One service per table** ("user service, address service"). Every action touches five of them. → Cut along business capabilities.
- **A shared database** between services. → One owner per table; others use the API or events.
- **Long synchronous chains.** Delays and failures add up. → Inform asynchronously, and set timeouts everywhere.
- **A saga without the failure cases.** → For each step ask: failed, no answer, answered twice?
- **CQRS and event sourcing everywhere.** → Use them where history or read load demands it.
- **Business logic in the gateway.** → Routing and protection only.
- **The big rewrite.** → Strangler fig, one part at a time, and delete the old one.

## Interview corner

**Q1. Monolith or microservices for a new product?**

<details><summary>Answer</summary>

A modular monolith. At the start the borders are unknown, the team is small, and speed counts. I would keep modules with clear interfaces and separate tables, so that a part can be extracted later. I would change my mind when several teams block each other's releases, or when one part needs very different scaling, technology or security. With 200 engineers from the first day the answer may differ.
</details>

**Q2. How do you split a table that two services need?**

<details><summary>Answer</summary>

First ask who *writes* it and what each side really needs. Often it is two concepts in one table: the catalogue needs title and cover, the warehouse needs weight and shelf. Then each side gets its own table with a common ID. If both truly need the same data, one becomes the owner, and the other asks through the API or keeps a copy that is fed by events. If both must change it in one transaction, the border is probably in the wrong place, and they belong together.
</details>

**Q3. Orchestration or choreography?**

<details><summary>Answer</summary>

Choreography for short chains and for pure reactions: a new listener needs no change elsewhere. Orchestration as soon as there are several steps, money or many failure cases, because the state is in one place and somebody can answer "what happened to this order?". Many systems mix both: an orchestrated core process publishes events, and unimportant followers listen.
</details>

**Q4. In your saga, the payment succeeded, but creating the parcel fails. What now?**

<details><summary>Answer</summary>

First repeat, with the same key and growing pauses, because most failures are temporary. That is why the parcel comes after the payment: this step should always succeed in the end. If it cannot (the address does not exist, the last copy is damaged), we compensate: refund and release, the order becomes `CANCELLED`, and the customer gets a message. After a time limit a person gets the case. The refund can fail too, so it is also repeated until it works, and an alarm watches the age of unfinished sagas.
</details>

**Q5. What is the difference between CQRS, event sourcing and event-driven architecture?**

<details><summary>Answer</summary>

*Event-driven:* services tell each other about facts by messages. It is about communication. *CQRS:* separate models for writing and reading. It is about queries. *Event sourcing:* the stored truth is the list of changes, not the current state. It is about storage. They fit together well: stored events can feed read models and inform others. But each one is useful alone, and I would introduce each only for its own reason.
</details>

## Exercises

### Exercise 1 — what does the split cost? (easy)

The product page of the bookshop is served by one program that is available 99.95 % of the time. After a split it needs the catalogue, prices, stock and reviews, one after the other, each with 40 ms and 99.95 % availability. Calculate the new availability and the time. How do you improve both without going back?

<details><summary>Solution</summary>

- **Availability:** 0.9995⁴ = 99.8 %, so 17.5 hours of downtime per year instead of 4.4.
- **Time:** 4 × 40 = 160 ms.
- **Improvements:** ask in parallel, then the page needs about 40 ms plus a little (the slowest call decides). Make stock and reviews *optional*: with a timeout of 100 ms the page appears without them. Then only catalogue and prices are essential: 0.9995² = 99.9 %. Cache the catalogue data, and most requests do not even need that service.
</details>

### Exercise 2 — find the borders (medium)

A proposal for the bookshop contains these services: *user service, address service, order service, order-item service, stock service, email service, validation service, PDF service*. Judge it and propose something better for 6 teams.

<details><summary>Solution</summary>

**Problems.** Several services are only tables: an address without a user and an order item without an order make no sense, and every checkout touches five services. "Validation" is a technical layer; its rules belong to the data they check. "PDF" and "email" are tools: useful as shared components, but without business meaning.

**Better:** *Catalogue and search* (books, authors, reviews) · *Customers* (account, addresses, login) · *Checkout and orders* (cart, order with its items, saga) · *Payment and invoices* (creates its own PDFs) · *Warehouse and shipping* (stock, parcels) · *Notifications* (mail and app messages, triggered by events). Six areas for six teams, each with its own data.

**And:** begin with these six as *modules*. Which of them ever becomes a service is a later decision.
</details>

### Exercise 3 — design the saga (medium)

The shop sells e-books with a gift card: (1) take the amount from the gift card, (2) get a licence from the publisher (an outside company, sometimes slow), (3) unlock the book in the customer's library. Describe the states, the order of the steps, and what happens if the publisher does not answer.

<details><summary>Solution</summary>

**Order:** *reserve* the amount on the gift card (can be released) → get the licence (the deciding step, costs money and cannot be returned) → take the reserved amount → unlock the book. The last two are under our control and are repeated until they succeed.

**States:** `PENDING` → `AMOUNT_RESERVED` → `LICENSED` → `COMPLETED`, or `REJECTED`. The orchestrator stores each state before the next command.

**The publisher does not answer:** the licence may exist or not. Do not release the money. Repeat the request with the same key (for example the order number) and growing pauses. The customer sees "your book is being prepared". If the publisher does not support such keys, ask for the status of our order number before you order again. After, say, 30 minutes: cancel at the publisher, *then* release the amount and inform the customer. If a licence arrives later, a daily comparison with the publisher's invoice finds it.

**Publisher says no:** release the amount, `REJECTED`, message to the customer.
</details>

### Exercise 4 — the split that did not help (hard)

A year ago a company turned its monolith into 25 services for 20 engineers. Now: a feature needs changes in four services on average, all are released together on Thursdays "to be safe", the services share one database, and the start page has become three times slower. The boss asks: "Should we go back to the monolith?" What do you answer?

<details><summary>Solution</summary>

**Diagnosis:** a distributed monolith. All signs are there: shared releases, a shared database, features that cross borders, long chains of calls. 25 services for 20 engineers means that everybody looks after more than one, so nobody has time for the product.

**Not a big step back either.** A second large rewrite has the same risks as the first. Proceed in steps:

1. **Measure:** which services change together in the version history? Which calls does the start page make?
2. **Merge** what always changes together. Perhaps 25 become five or six areas, one per team of three to five people. Merging is mostly simple: network calls become function calls.
3. **Give each table one owner,** starting with the tables that cause the most trouble. Take away the write rights of the others.
4. **Start page:** calls in parallel, optional parts with timeouts, a cache.
5. **Independent releases:** contract tests between the areas instead of a common Thursday. Success is measured by the number of releases per area and by the time from an idea to production.

**The answer to the boss:** "Neither back nor on as before. We need fewer, larger parts with clear owners. The number of services was never the goal."
</details>

## Recap

- Microservices buy independent releases for many teams, and pay with the problems of a distributed system.
- The default is a modular monolith. Extract a part when the border is clear, the need is concrete, and you can operate it.
- Cut along business capabilities. Each piece of data has one owner.
- Ask synchronously, inform asynchronously. Contracts only grow.
- A saga replaces the common transaction: visible intermediate states, compensations, repeatable steps, and a plan for "no answer".
- CQRS and event sourcing are tools for special places.
- Replace old systems with a strangler fig, one part at a time, and delete what is replaced.

## Go deeper

- [Microservices (James Lewis and Martin Fowler)](https://martinfowler.com/articles/microservices.html) — the article that defined the term in 2014, with the characteristics and the costs.
- [Microservice premium](https://martinfowler.com/bliki/MicroservicePremium.html) — one page and one curve: why simple systems should stay simple.
- [microservices.io — saga](https://microservices.io/patterns/data/saga.html) — the pattern with examples in both styles; the site describes all other patterns of this lesson too.
- [Sam Newman — backends for frontends](https://samnewman.io/patterns/architectural/bff/) — when one BFF per client pays off, and who should own it.
- [Martin Fowler — event sourcing](https://martinfowler.com/eaaDev/EventSourcing.html) — the detailed explanation with replays and corrections.
- [Sagas (Garcia-Molina and Salem, 1987)](https://www.cs.cornell.edu/andru/cs711/2002fa/reading/sagas.pdf) — the original paper, readable and short.

**Next:** [02-case-studies · lesson 01 — URL shortener](../02-case-studies/01_url_shortener.md).
