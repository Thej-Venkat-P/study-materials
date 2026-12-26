# SD-00 · Run the framework on a meeting-room booking service

**Lesson:** [00 — How to approach system design](../01-fundamentals/00_how_to_approach_system_design.md) · ~60 min (45 min design + 15 min review) · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** *"Design a meeting-room booking service for our company."* That is all the interviewer says. When you ask, you get these facts:

- 60,000 employees and 2,000 rooms, in 12 offices across 5 time zones.
- An employee makes about one booking every two days, and looks at room availability about 10 times a day.
- A tablet hangs outside every room and shows "free" or "busy until 11:00". It asks the server for news every 30 seconds.
- Meetings can repeat ("every Monday at 10:00").

Targets:
- **Correctness:** two people must never both hold the same room at the same time.
- **Latency:** the availability view loads in under 300 ms at p99.
- **Availability:** 99.9 % during office hours.

This assignment trains the **method**, not a big architecture. Set a timer and write down the minute at which you start each step.

**Deliver:**
- your clarifying questions, and the assumption you make for each one;
- functional and non-functional requirements, and a list of what is out of scope;
- estimates, each with one sentence on what it decides;
- the API and the data model;
- one diagram;
- two deep dives of your choice, with the alternative you rejected;
- three trade-offs, and your time log.

**Rubric — a strong answer:**

- [ ] Spends about five minutes on questions and scope before drawing anything, and writes the requirements down with numbers.
- [ ] Finds out that this is a **small** system (a few requests per second for people, about 67 per second for the tablets) and says what that rules out: no sharding, no cache cluster, no event platform.
- [ ] Defines a small API: search free rooms, create a booking, cancel it, read one room's schedule.
- [ ] Makes double booking impossible **in the database**, not by checking first in application code.
- [ ] Draws one diagram with at most eight boxes and walks through one write and one read.
- [ ] Chooses deep dives that belong to *this* problem (conflicts, repeating meetings, time zones, no-shows) and not generic ones.
- [ ] Names at least three trade-offs in the form "I chose A over B because …, and I would switch if …".
- [ ] Explains what users see when the service is down.
- [ ] Stays within the time plan: the diagram is finished by minute 25, and at least 10 minutes go to deep dives.

**Hints**

<details><summary>Hint 1</summary>

Compute the load of the tablets separately from the load of the people. Which one is larger? Does either come close to what one database can do (about 10,000 simple indexed reads per second)?
</details>

<details><summary>Hint 2</summary>

"First check whether the room is free, then insert the booking" has a race: two requests can both see a free room. What could the database itself refuse to store?
</details>

<details><summary>Hint 3</summary>

"Every Monday at 10:00" means 10:00 on the wall clock in that office. What happens to a stored UTC time when the clocks change in March?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Questions worth asking.** Can anybody book any room? How far ahead (assume 12 months)? Do we send calendar invitations (assume another system does)? Is a no-show released (assume yes, after 10 minutes)?
2. **Requirements.** Search free rooms by office, time and size; book, cancel, repeat; show a schedule per room. No double booking, p99 under 300 ms, 99.9 % in office hours. Out of scope: video links, catering, visitor passes.
3. **Estimates** (1 day ≈ 10⁵ s).
   - Bookings: 60,000 × 0.5 = 30,000 per day ≈ **0.3 per second**.
   - Availability views: 60,000 × 10 = 600,000 per day ≈ **6 per second**. Office traffic is concentrated just before the full hour, so assume a peak of 10 × average instead of the usual 3 ×: about **60 per second**.
   - Tablets: 2,000 ÷ 30 s ≈ **67 per second**, all day.
   - Storage: 30,000 × 500 bytes = 15 MB per day ≈ **5.5 GB per year**.
   - *Decision:* everything fits on one small relational database. The interview is about correctness, not scale.
4. **API.** `GET /rooms?office=…&from=…&to=…&seats=…` · `POST /bookings` · `DELETE /bookings/{id}` · `GET /rooms/{id}/schedule?date=…`
5. **Data model.** `rooms(id, office_id, seats, time_zone)` and `bookings(id, room_id, starts_at, ends_at, organiser_id, series_id, status)`. For a repeating meeting, a `series` row holds the rule, the local start time and the time-zone name.
6. **Diagram.** Browser and tablets → load balancer → two app servers → one primary database with a standby in another zone. A small background worker releases no-shows.
7. **Deep dive: double booking.** Alternatives: (a) check and then insert — wrong, it races; (b) lock the room row, check, insert — correct and simple; (c) a constraint in the database — PostgreSQL can refuse two rows with the same room and overlapping times (an *exclusion constraint*). Choose (c): it holds even if a future program forgets the check. The loser of the race gets `409 Conflict` and a list of free rooms.
8. **Deep dive: repeating meetings.** Store the rule *and* one row per occurrence for the next 12 months, so that conflicts are checked by the same constraint. Create the occurrences from the **local** time and the time-zone name, so that 10:00 stays 10:00 when the clocks change. If 2 of 52 dates are taken, report those two and let the user choose.
9. **Failure.** If the service is down, tablets keep showing the last schedule they received, with the time of the last update. A standby database takes over within minutes.
10. **Trade-offs.**
    - Polling every 30 s over a push connection: 67 requests/s are cheap, and "busy" may be 30 s late. Switch to push if the tablets must react within a second.
    - One database over anything distributed: strong guarantees for free. Switch only if the product is sold to thousands of companies.
    - Occurrences as rows over computing them on every read: more rows, much simpler conflict checks.
</details>

**More practice:**

- [PostgreSQL — constraints on ranges](https://www.postgresql.org/docs/current/rangetypes.html#RANGETYPES-CONSTRAINT) — the official documentation uses exactly this problem, a room reservation, as its example.
- [Hello Interview — delivery framework](https://www.hellointerview.com/learn/system-design/in-a-hurry/delivery) — another time plan, to compare with your time log.
- [System Design Primer — how to approach a system design interview question](https://github.com/donnemartin/system-design-primer#how-to-approach-a-system-design-interview-question) — a compact version of the same steps, with many problems to repeat them on.
