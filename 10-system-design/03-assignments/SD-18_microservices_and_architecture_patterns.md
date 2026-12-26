# SD-18 · Splitting the monolith of a travel-booking site

**Lesson:** [18 — Microservices and architecture patterns](../01-fundamentals/18_microservices_and_architecture_patterns.md) · ~60 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A travel site sells flights and hotels. Everything runs in one twelve-year-old application with one relational database of 400 tables. **90 engineers in 9 teams** work on it.
- There is **one release per week**, all teams together. One release in five has to be rolled back.
- At peak there are **5,000 requests per second**. 90 % of them are searches, and a search costs about ten times as much computing time as any other request, so one server handles only about 100 searches per second. During campaigns the number of searches triples.
- A booking of a trip needs three steps: reserve the flight with an airline, reserve the hotel with a partner, charge the credit card. Today this is one long function in the code. When it crashes in the middle, an employee repairs the booking by hand, about 40 times per week.
- The loyalty team waits up to a week to change one rule about bonus points.
- The management says: "We want microservices within a year."

The site must stay online during the whole change, and new features must continue to appear.

**Deliver:**
- the goals behind the wish for microservices, as numbers you can check in a year;
- your target picture: what becomes a service of its own, what stays together, and why;
- the order of the steps, and a plan for the first six months;
- who owns which data, and how the other parts get it;
- the booking of a trip as a saga, with the failure cases;
- what you would *not* do, and the signs that tell you to stop or turn back.

**Rubric — a strong answer:**

- [ ] Questions the goal "microservices" and replaces it with measurable ones (releases per week, share of failed releases, search cost, manual repairs).
- [ ] Calculates the servers for searches and for the rest, and concludes that search is the part that needs its own scaling.
- [ ] Draws boundaries along business areas and teams, not along layers or tables; ends with a handful of services, not with fifty.
- [ ] Creates modules with clear borders *inside* the monolith before cutting anything out.
- [ ] Uses a strangler fig: a routing layer, one part at a time, each step reversible, the old code deleted at the end.
- [ ] Gives every table exactly one owner, and names the way other parts read the data (API or copy by events).
- [ ] Designs the saga with states, idempotent steps, compensations and a decision about the order of the steps, including the case "the airline does not answer".
- [ ] Plans the platform work (pipelines, monitoring, tracing) as part of the project, not as a surprise.
- [ ] Names conditions for stopping, and does not promise that everything will be split.

**Hints**

<details><summary>Hint 1</summary>

Collect the complaints first: releases, search load, hand-made repairs, the waiting loyalty team. For each one ask: would a separate service cure it? Would something cheaper cure it too?
</details>

<details><summary>Hint 2</summary>

Calculate how many servers the 4,500 searches per second need, and how many the other 500 requests need. What does that say about the part to separate first?
</details>

<details><summary>Hint 3</summary>

In the booking, three outside companies are involved, and none of them takes part in your database transaction. Which of the three steps is the hardest to undo? Put it where a later failure is least likely.
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Goals for one year.** Each team can release its own part on any day. Failed releases fall from 20 % to below 5 %. Search can grow to three times its size without the rest. Manual repairs of bookings fall from 40 to below 2 per week. "Number of microservices" is not a goal.
2. **Numbers.** Searches: 4,500/s ÷ 100 = 45 servers, 135 during a campaign. Everything else: 500/s ÷ 1,000 = one server, so two or three for safety. The other modules have no scaling problem at all.
3. **Target.** A *modular* monolith (booking, customer accounts, back office), plus four services: **search**, **loyalty**, **payment** and **notifications**. Reasons: search because of its load, loyalty because of its changes, payment because of security rules and a small surface, notifications because it is simple and used by everybody.
4. **Order.**
   - *Months 1–2:* pipelines, central logs and traces, a routing layer in front. Modules inside the monolith, with a check in the build that forbids access to foreign tables. Automatic tests for the ten most important user journeys. Already now, daily releases of the monolith become possible.
   - *Month 3:* **notifications** as the exercise: little risk, and all teams learn the platform.
   - *Months 4–6:* **search**: it only reads. It gets its own index, fed by change events from the monolith. Move 1 %, 10 %, 100 % of the searches, compare results and conversion, then delete the old code.
   - *Later:* loyalty, then payment. After each step, check the goals again.
5. **Data.** Each table has one owner. Loyalty gets "trip completed" events and keeps its own points account. Search holds copies of offers and prices, and the booking step always asks for the current price again. Nobody reads foreign tables, and reports use a separate analytical copy.
6. **Saga for a trip,** controlled by an orchestrator in the booking module, with its state in the database:
   - authorise the card (the amount is reserved, not taken) → reserve the hotel (free cancellation) → book the flight → capture the money → confirm to the customer.
   - The flight comes last of the reservations, because it is the hardest to cancel.
   - Hotel fails: cancel the authorisation. Flight fails: cancel the hotel and the authorisation.
   - *The airline does not answer:* do **not** assume failure. The state becomes "flight unknown", and the orchestrator asks for the result with the same request key until it knows. The customer sees "we are confirming your trip".
   - Capturing the money is repeated until it works. If it still fails after some hours, an employee gets a case with the complete history.
7. **What not to do.** No rewrite from zero. No split of booking into flight-booking, hotel-booking and basket services: they change together. No shared database "for the beginning". No service mesh for five services.
8. **Stop signs.** Two services must always be released together: merge them. The first service took more than four months: improve the platform before continuing. If daily releases of the modular monolith already satisfy the teams, stop after search.

Main trade-offs to mention:
- fewer services keep transactions simple, but share releases;
- copies of data make services independent and slightly out of date;
- months of platform work before the first visible benefit: say this to the management at the beginning.
</details>

**More practice:**

- [Martin Fowler — Strangler Fig](https://martinfowler.com/bliki/StranglerFigApplication.html) — compare your order of steps with the advice there.
- [microservices.io — saga pattern](https://microservices.io/patterns/data/saga.html) — redraw your trip booking as a choreography, and list what becomes harder.
- [Shopify — deconstructing the monolith](https://shopify.engineering/deconstructing-monolith-designing-software-maximizes-developer-productivity) — a large company that chose modules instead of services.
