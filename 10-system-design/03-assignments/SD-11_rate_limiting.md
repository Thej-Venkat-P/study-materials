# SD-11 · Fair limits for a weather-data API

**Lesson:** [11 — Rate limiting](../01-fundamentals/11_rate_limiting.md) · **Lab:** [rate limiting lab](../01-fundamentals/11_rate_limiting_lab.ipynb) · ~45 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A company sells weather data through an API. It answers **100 million requests per day** from three regions (Europe, America, Asia), with 40 gateway servers in total.

| Plan | Customers | Promise |
|---|---|---|
| Free | 200,000 keys | 1,000 requests per day |
| Pro | 1,800 keys | 100,000 per day, up to 20 per second |
| Business | 200 keys | 2 million per day, up to 100 per second; extra requests are billed |

What happens in practice:
- **Every full hour** thousands of customers' scheduled jobs start in the same second. The rate jumps from about 1,000 to **12,000 requests/s** for some seconds. The servers can handle 5,000/s.
- `GET /forecast` costs about 2 ms and comes from a cache. `GET /history` can ask for ten years of data and keeps a database busy for **5 seconds**.
- Some users register 50 free keys to get around the daily limit.
- A bug in a widely used phone app once repeated failed requests without a pause.

Targets: the check may add at most **2 ms** at p99. The bill of the Business customers must be exact. When the limiter fails, paying customers must still get data.

**Deliver:**
- which limits you define (per second, per day, concurrent, by cost), for whom, and with which algorithm;
- where they are checked and where the counters live, with an estimate of memory and operations per second;
- how a limit works for a customer who uses all three regions;
- the plan for the full hour;
- the answer to a refused request, and what you tell client developers;
- what happens when the counter store is down, and how you notice wrong limits.

**Rubric — a strong answer:**

- [ ] Separates a short-term limit (protects the servers) from a daily quota (the product) and from billing (must be exact), with different accuracy for each.
- [ ] Gives a reason for the algorithm, and numbers for rate **and** burst size.
- [ ] Prices `/history` by cost or limits its concurrency instead of counting it like a forecast.
- [ ] Estimates counters, memory and store operations, and finds that one small store per region is enough.
- [ ] Uses an atomic operation and can say what goes wrong without it.
- [ ] States an honest rule for three regions, including the possible overshoot.
- [ ] Handles the full hour with several measures, not with a limit alone.
- [ ] Returns `429` with `Retry-After`, and distinguishes it from `503`.
- [ ] Decides per plan between fail-open and fail-closed, keeps a local safety limit, and monitors refusals per plan.

**Hints**

<details><summary>Hint 1</summary>

"1,000 per day" and "20 per second" protect different things. Which one may be wrong by 5 %, and which one may not? Which must survive a restart of the counter store?
</details>

<details><summary>Hint 2</summary>

Add up what you have promised: 1,800 × 20 + 200 × 100 = 56,000 requests per second, but you can serve 5,000. Why is that normally all right, and what do you need for the moment in which it isn't?
</details>

<details><summary>Hint 3</summary>

At the full hour every single customer is *within* the limit. Which mechanism looks at the total instead of at one customer? And what could you change so that the wave doesn't arise at all?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Load.** 100 million per day ≈ 1,000/s on average, 3,000/s at a normal peak, 12,000/s at the full hour against a capacity of 5,000/s.
2. **Limits.**
   - **Per second:** token bucket per key. Pro: 20/s, capacity 100. Business: 100/s, capacity 500. Free: 1/s, capacity 10. May be slightly wrong.
   - **Per day:** a counter per key and day (UTC). It is the product, so it must survive restarts; an error of a few requests is harmless.
   - **Billing:** *not* taken from the limiter. Every answered request writes a usage event to a log ([lesson 09](../01-fundamentals/09_message_queues_and_streaming.md)), and the bill is counted from these events, with duplicates removed.
   - **Cost:** a forecast costs 1 token, history 1 token per month of data. In addition at most 2 history requests **at the same time** per key, because slow requests are dangerous through their number, not their rate.
3. **Counters.** 202,000 keys × 2 counters × about 150 bytes ≈ **60 MB**. 3,000 requests/s × 2 operations = 6,000/s, at the full hour 24,000/s. One Redis node (about 100,000 simple operations/s) is enough; each region has its own with a replica. The check costs one round trip inside the region, about 0.5 ms.
4. **Order of checks at the gateway:** key valid → local emergency limit → token bucket and daily counter in one atomic script → backend.
5. **Three regions.** A shared counter would cost about 150 ms per request. So: a token bucket **per region** with the full rate, which means a customer who uses all three can reach three times the rate per second. For the daily quota, regions exchange their counts every few seconds; the overshoot is at most a few seconds of traffic. Write this down as a known, accepted error.
6. **Full hour.** (a) Global load shedding: above 5,000/s refuse Free first, then Pro, with `503` and a random `Retry-After` between 5 and 60 s. (b) Forecasts change a few times per hour, so cache them at the edge, which removes most of the wave. (c) Advise customers to start jobs at a random minute, and make the official client libraries do so. (d) Don't reset all daily quotas at midnight UTC; that would create a second wave.
7. **Refusals.** `429` + `Retry-After` for "you are too fast" or "quota used up" (then until the reset), with a `code` that tells the two apart. `503` for "we are overloaded". Client libraries wait, add a random part, and give up after a few attempts.
8. **Many keys, one person.** Limit registrations per e-mail, payment method and IP address; an extra limit per IP or network for Free keys, generous enough for a university behind one address.
9. **Store down.** Fail open for paying plans, with an in-memory limit per server (a share of the global limit × 2). Fail closed or strongly reduced for Free. Alert at once: the database is now less protected.
10. **Monitoring.** Refused requests per plan and reason, customers with more than 1 % refusals, latency of the check, share of requests decided by the fallback. New limits run for a week in **shadow mode** (count, don't refuse) before they are switched on.

Main trade-offs to mention: exact global limits against latency; generous bursts against protection; one bucket with costs against separate limits per endpoint.
</details>

**More practice:**

- [Scaling your API with rate limiters (Stripe)](https://stripe.com/blog/rate-limiters) — four kinds of limiters in one real API. Which of them does your design contain?
- [GitHub REST API — rate limits](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api) — a public API with primary limits, points and concurrency limits. Compare the documentation with your answer.
