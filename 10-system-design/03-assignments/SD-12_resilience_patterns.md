# SD-12 · Comparing flight prices with 20 slow partners

**Lesson:** [12 — Resilience patterns](../01-fundamentals/12_resilience_patterns.md) · **Lab:** [resilience lab](../01-fundamentals/12_resilience_patterns_lab.ipynb) · ~60 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A website compares flight prices. For each search it asks **20 partners** (airlines and agencies) over their APIs and shows the offers sorted by price. There are **3 million searches per day**.

What is known about the partners:

| | Value |
|---|---|
| Typical answer time | 0.8 s (median), 2.5 s (95 %), 6 s (99 %) |
| Failures | each partner is unreachable or broken for a few hours per month |
| Bad days | sometimes a partner accepts the connection and then doesn't answer for 30 s or more |
| Limits | most allow 50 requests per second, some answer `429` with `Retry-After` |

Today the server calls all partners in parallel and waits for the slowest, without a time limit. When one partner hangs, the whole site becomes slow, and after a few minutes nothing works, not even pages that need no partner.

Requirements:
- The first offers appear within **1 second**, the final list after at most **4 seconds**.
- A failed partner must not be noticeable to users, apart from its missing offers.
- When the user clicks an offer, the site asks that partner for the current price and creates a **booking** there. A double booking costs real money.
- On the first day of the holiday sale, traffic is five times the normal peak.

**Deliver:**
- the arithmetic: calls per second, calls open at the same time, what one hanging partner does;
- time limits for one partner call and for the whole search;
- which calls you repeat, how often, and which never;
- isolation between partners (bulkheads, circuit breakers) with concrete settings;
- how the browser gets the results step by step, and what it shows for a missing partner;
- the rules for the booking call after a timeout;
- the plan for five times the traffic;
- what you monitor per partner.

**Rubric — a strong answer:**

- [ ] Calculates the open calls with Little's law and shows why one hanging partner takes the whole site down.
- [ ] Has one deadline for the search; partner time limits follow from it, not the other way round.
- [ ] Shows partial results and says honestly that a partner is missing.
- [ ] Limits concurrency and has a circuit breaker **per partner**, with numbers.
- [ ] Doesn't blindly retry searches: explains why a retry after 2.5 s is useless here, and that partners have limits.
- [ ] Uses a short cache and merges identical searches to stay below the partners' limits.
- [ ] Treats booking differently: idempotency key, or ask for the status after a timeout; never a blind repetition.
- [ ] Decides beforehand what is switched off first under overload.
- [ ] Monitors answer time, error rate, breaker state and share of searches with complete results, per partner.

**Hints**

<details><summary>Hint 1</summary>

If each partner answers within 2.5 s in 95 % of the cases, how often do all 20 answer within 2.5 s? The result tells you whether "wait for everybody" can work at all.
</details>

<details><summary>Hint 2</summary>

Little's law: open calls = calls per second × duration. Calculate it for one partner with 0.8 s and with 30 s. Where do these calls wait, and who else needs that place?
</details>

<details><summary>Hint 3</summary>

A booking request timed out after 10 seconds. There are three possible truths: it never arrived, it is still being worked on, it succeeded. Which next step is right in all three cases?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Arithmetic.**
   - 3 million ÷ 10⁵ s = 30 searches/s, **90/s at peak**. × 20 partners = 1,800 calls/s.
   - All 20 within the 95 % time: 0.95²⁰ ≈ **36 %**. Two of three searches would wait for at least one slow partner.
   - One partner normally: 90/s × 0.8 s ≈ 72 open calls. Hanging for 30 s: 90 × 30 = **2,700**. Without isolation they use up all threads, connections or memory of the servers, also for the other 19.
2. **Deadline.** The search has 4 s in total. Each partner call gets at most 3.5 s, so 0.5 s remain for sorting and sending. Connection set-up has its own limit of about 0.5 s, because a dead server should be noticed quickly.
3. **Partial results.** The server opens a stream to the browser (server-sent events) or the browser polls the search every 500 ms. Offers appear as they arrive. After 4 s: "17 of 20 providers answered". Late answers still go into the cache for the next user.
4. **Repetition.**
   - Searches: no retry after a timeout; there is no time left, and the partner is already slow. One quick retry only for a refused *connection* in the first 300 ms, within a budget of 10 %.
   - `429`: not before `Retry-After`; until then use the cache.
5. **Isolation per partner.**
   - At most 150 open calls (twice the normal 72); more are refused at once and count as "partner missing".
   - Circuit breaker: opens when 50 % of at least 40 calls in 30 s fail **or take longer than 3 s**, waits 20 s, then 5 test calls. While it is open, the search doesn't wait for this partner at all.
   - 90 searches/s are more than the 50/s a partner allows. A cache per route, date and number of passengers for 2–5 minutes, and merging of identical running searches, must answer at least 45 % of the calls. A token bucket per partner ([lesson 11](../01-fundamentals/11_rate_limiting.md)) guards the limit.
6. **Booking.** A separate path with its own connections, so that searches can't block it.
   - First ask for the current price, show changes, then book with an **idempotency key** stored before the call.
   - After a timeout: status "being checked". Repeat with the **same** key if the partner supports keys. Otherwise look the booking up by our reference number; only if the partner says "unknown" book again. If that isn't possible either, a person decides.
   - Time limit 30 s instead of 3.5 s: here a wrong "failed" is worse than waiting.
7. **Five times the traffic** (450 searches/s).
   - Longer cache times (15 minutes, with a note) for popular routes, prepared before the sale.
   - Under overload, in this order: switch off extras (price calendar, similar destinations), ask only the ten most important partners, serve searches only from the cache. Bookings always go first.
   - Queue of waiting searches short: better a quick "please try again" than an answer after 20 s.
8. **Monitoring.** Per partner: answer time (median, 99 %), share of errors and timeouts, open calls, breaker state, cache hit ratio. For the site: time to the first offer, share of searches with all partners, bookings in "being checked" for more than 5 minutes (wakes somebody up).

Main trade-offs to mention: completeness against speed; cache time against wrong prices (hence the price check before booking); strict breakers against losing a partner that was only slow for a moment.
</details>

**More practice:**

- [The Tail at Scale (Dean and Barroso)](https://research.google/pubs/the-tail-at-scale/) — why the slowest of many parallel calls dominates, and what Google does about it.
- [Bulkhead pattern (Azure Architecture Center)](https://learn.microsoft.com/en-us/azure/architecture/patterns/bulkhead) — isolation of partners as a general pattern.
- [Circuit Breaker pattern (Azure Architecture Center)](https://learn.microsoft.com/en-us/azure/architecture/patterns/circuit-breaker) — a list of questions to ask before you choose the settings.
