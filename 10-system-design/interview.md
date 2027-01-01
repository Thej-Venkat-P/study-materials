# System design interview questions — connect the lessons, decide, give a number

**10 · System design › Interview bank** · 106 questions · Level: Core · updated: 2027-01-02

**How to use this.** Read a question, answer it **aloud** for up to two minutes, and only then open the answer. Every lesson has its own "Interview corner" about its details. The questions here are different: they connect several lessons, set a limit, ask for a number, or ask what breaks first. If your answer was shaky, go back to the lesson named at the end.

**Contents:** [Basic](#basic) (Q1–Q19) · [Intermediate](#intermediate) (Q20–Q39) · [Advanced](#advanced) (Q40–Q52) · [More systems](#more-systems) (Q53–Q82) · [Low-level design](#low-level-design) (Q83–Q106) · [Decision tree](#what-is-overloaded-and-what-helps) · [Flashcards](#trade-off-flashcards) · [Numbers](#numbers-to-know-by-heart) · [Phrases](#phrases-that-help-and-phrases-that-hurt) · [Mock interviews](#mock-interview-plan)

**How you are assessed.** Nobody counts your boxes. Interviewers judge four things: whether you find the real problem, whether your design works from end to end, how deep your knowledge goes, and how you decide and communicate. [Lesson 00](01-fundamentals/00_how_to_approach_system_design.md) explains each of them, and what changes between a junior and a senior interview.

**A good spoken answer** has four parts: the decision, the reason (best with a number), the price, and when you would change your mind. "I read profiles from a replica, because 95 % of the load is reads. The price is a short delay. If users must see their own change at once, I read their own profile from the primary."

All estimates use 1 day ≈ 10⁵ seconds, peak = 3 × average and decimal units, unless the text says otherwise.

---

## Basic

**Q1. "Design a photo-sharing app." You may ask only three questions before you start. Which ones?**

<details><summary>Answer</summary>

I take the three whose answers change the design most.

1. **How many people use it per day, and how many photos do they view for each upload?** This separates one database from a large system, and shows whether reads or writes are the problem.
2. **How soon must followers see a new photo?** "Within ten seconds" allows queues, caches and copies. "Immediately" doesn't.
3. **What must never happen?** Losing a photo, or showing a private one, deserves more effort than a wrong like count.

Everything else I assume aloud, so that the interviewer can correct me.

Lesson: [How to approach system design](01-fundamentals/00_how_to_approach_system_design.md)
</details>

**Q2. 20 million people use an app every day. Each opens it 6 times, and each opening sends 3 requests. How many app servers do you need?**

<details><summary>Answer</summary>

20 M × 6 × 3 = 360 million requests per day. Divided by 10⁵ seconds that is 3,600 per second on average, and about 11,000 at peak. One app server handles about 1,000 requests per second, and I plan for 60 %, so 600: that makes **18 servers**. In three zones, of which one may fail, I need 1.5 times as many: 27. The weakest number is the 1,000, so I would measure it first. The conclusion: a few dozen equal servers, nothing exotic.

Lessons: [Estimation](01-fundamentals/01_estimation_and_latency_numbers.md), [Availability](01-fundamentals/02_scalability_availability_reliability.md)
</details>

**Q3. A page makes 20 small calls, one after the other. Is that a problem?**

<details><summary>Answer</summary>

It depends on the distance. Inside a data centre a round trip takes about 0.5 ms, so 20 calls cost 10 ms: not nice, but harmless. If the called service is on another continent, it is 20 × 150 ms = **3 seconds**, and no faster server repairs that. The first fix is one call that asks for all 20 things together. The second is to send independent calls in parallel, so that only the slowest counts. The third is to move the data closer.

Lesson: [Estimation and latency numbers](01-fundamentals/01_estimation_and_latency_numbers.md)
</details>

**Q4. Your service needs three other services for every request. Each of them is available 99.9 % of the time. What can you promise?**

<details><summary>Answer</summary>

Less than 99.9 %. In a chain the availabilities multiply: 0.999³ = 99.7 %, about 2.2 hours of failure in 30 days, before I count my own. So I ask which of the three are really needed *in this moment*. Recommendations can be left out when they are missing. A statistics call can go through a queue. If only one critical service remains, I reach 0.999 × 0.999 = 99.8 % together with my own 99.9 %. Removing a dependency from the request path is usually cheaper than adding another nine to it.

Lessons: [Availability](01-fundamentals/02_scalability_availability_reliability.md), [Resilience patterns](01-fundamentals/12_resilience_patterns.md)
</details>

**Q5. Your app runs on one server. What must change before you can start a second one?**

<details><summary>Answer</summary>

Everything that the server keeps for itself must move out, so that any server can answer any request:

- login sessions in memory → a shared store;
- uploaded files on the local disk → object storage;
- counters and rate limits in memory → a shared store too;
- a scheduled job inside the app → it would now run twice, so it needs a claim in the database;
- database connections → two servers open twice as many, so check the limit.

Then I add a load balancer with a health check. "Stateless" doesn't mean that there is no state. It means that the state lives somewhere shared and redundant.

Lessons: [Scalability](01-fundamentals/02_scalability_availability_reliability.md), [Load balancing](01-fundamentals/03_load_balancing_and_proxies.md)
</details>

**Q6. You need 24 servers at peak, and one availability zone may fail. Do you use two, three or four zones?**

<details><summary>Answer</summary>

The zones that survive must carry everything, so I need *z ÷ (z − 1)* times the capacity:

- two zones: 48 servers, 24 in each;
- three zones: 36 servers, 12 in each;
- four zones: 32 servers, 8 in each.

I take **three**. The step from two to three saves 12 servers, the next one only 4. Three zones also help the database: systems that decide by majority need three places. The spare servers must be running already, because in a zone failure everybody asks for new ones at the same time.

Lesson: [Scalability, availability and reliability](01-fundamentals/02_scalability_availability_reliability.md)
</details>

**Q7. Where would you cache these four things: the logo, a product description, a login session, today's exchange rate?**

<details><summary>Answer</summary>

- **Logo:** in the browser and the CDN for a year, with a version in the file name. A new logo gets a new name.
- **Product description:** the same for everybody and read by all servers, so a shared cache such as Redis, with a lifetime of minutes and a delete when it changes.
- **Exchange rate:** tiny and needed all the time, so in the memory of each app server, for one minute.
- **Session:** this is a trick question. Redis is a good place, but here it is not a cache: there is no other copy. If it is lost, everybody is logged out, so it needs a replica.

Lessons: [Caching](01-fundamentals/04_caching.md), [CDN and edge](01-fundamentals/05_cdn_and_edge.md)
</details>

**Q8. At 50,000 reads per second, the cache hit ratio rises from 90 % to 95 %. Why should anybody be excited?**

<details><summary>Answer</summary>

Because the database sees the *misses*. They fall from 5,000 to 2,500 per second: five percentage points halve its load. The last few percent are worth more than the first fifty.

The second half of the answer is a warning. Without the cache, all 50,000 reads would reach a database that handles about 10,000 simple ones. So the cache is no longer an optimisation: the system can't live without it. I would give it a replica and decide what happens when it is empty.

Lesson: [Caching](01-fundamentals/04_caching.md)
</details>

**Q9. The first byte of a page arrives after 1.25 seconds. The user is 150 ms (one round trip) away, and the database query takes 800 ms. CDN or index first?**

<details><summary>Answer</summary>

A new connection needs three round trips, so the time is 3 × 150 + 800 = 1,250 ms.

- **CDN only**, page not cacheable, edge 10 ms away: 3 × 10 + 150 + 800 = 980 ms.
- **Index only**, query now 10 ms: 450 + 10 = 460 ms.
- **Both:** 30 + 150 + 10 = 190 ms.

The index comes first: it saves more, takes an hour, and frees the database for all users. The CDN is a good second step. I would always split the time into its parts before choosing a tool.

Lessons: [CDN and edge](01-fundamentals/05_cdn_and_edge.md), [Databases](01-fundamentals/06_databases_in_system_design.md)
</details>

**Q10. An online shop has orders, sessions, product photos, click events and a search box. Which stores do you use on the first day, and which later?**

<details><summary>Answer</summary>

**First day:** a relational database for orders and customers, because money needs transactions and I don't know all queries yet. Object storage for photos, with only the key in the database. Sessions can live in the database too, and its full-text search is enough for the search box.

**Later, each for a reason I can name:** Redis when sessions and hot reads disturb the database, a log plus a columnar store when marketing analyses the clicks, a search engine when ranking and filters become important. Each new store needs backups, monitoring and a way to stay in step with the others.

Lesson: [Databases in system design](01-fundamentals/06_databases_in_system_design.md)
</details>

**Q11. Writes keep your primary database 60 % busy. You add five read replicas. How much do you gain?**

<details><summary>Answer</summary>

Less than it sounds. Every replica must repeat all writes, so each has only 40 % left for reads: 5 × 0.4 = **2 nodes** of read capacity, about 20,000 simple reads per second. For writes I gain nothing. If writes grow to 90 %, the same five replicas are worth half a node. So replicas are right for a system that mostly reads. Here I would first look for ways to write less: batching, unused indexes, event data that belongs elsewhere.

Lesson: [Databases in system design](01-fundamentals/06_databases_in_system_design.md)
</details>

**Q12. A user registers. Which steps belong in the request, and which don't?**

<details><summary>Answer</summary>

I ask for each step: what would we tell the user if it failed ten minutes later?

**In the request:** check the input, make sure that the e-mail address is unique, store the account. If one of these fails, the answer "welcome" was wrong.

**Behind a queue:** the confirmation e-mail, the entry in the customer system, the statistics. If they fail, we try again and nobody has to take back a promise. The response becomes faster, and an outage of the mail provider can't stop registrations.

The event must not get lost, so I store it in the same transaction as the account (an outbox).

Lesson: [Message queues and streaming](01-fundamentals/09_message_queues_and_streaming.md)
</details>

**Q13. 1,200 messages per second arrive, and the workers manage 1,000. A colleague says: "No problem, we have a queue." What do you answer?**

<details><summary>Answer</summary>

The queue grows by 200 messages per second. After one hour 720,000 are waiting, and a new message waits 720,000 ÷ 1,000 = 720 s, that is **12 minutes**. After a day it is hours. A queue moves work in time; it doesn't remove any. So the question is whether 1,200 is a peak or the normal rate. A peak of an hour is fine if 12 minutes of delay hurt nobody. If it is permanent, we need more workers, faster work, or fewer messages. In both cases I set an alert on the age of the oldest message.

Lesson: [Message queues and streaming](01-fundamentals/09_message_queues_and_streaming.md)
</details>

**Q14. Every message may arrive twice. Name three ways to make the consumer safe.**

<details><summary>Answer</summary>

1. **Make the change repeatable by nature.** "Set the status to shipped" can run twice; "add one" can't. With a version number, older events are ignored as well.
2. **Remember what was done.** Store the event ID under a unique constraint, in the *same transaction* as the effect. The second attempt fails on the constraint, and I skip it.
3. **Pass a key on.** If the effect is outside, such as a payment or an e-mail, I send an idempotency key derived from the event, and the provider ignores the repetition.

The usual mistake is to check in one step and act in another: two copies processed at the same time both find nothing.

Lessons: [Message queues and streaming](01-fundamentals/09_message_queues_and_streaming.md), [API design](01-fundamentals/10_api_design.md)
</details>

**Q15. Your API answers every problem with `500`. Who suffers?**

<details><summary>Answer</summary>

**The clients:** they can't tell whether to repeat, to correct the request, or to give up. So their programs repeat requests that can never succeed.

**We:** these useless retries are extra load, worst when we are already in trouble. And our monitoring is blind, because a customer's typing error counts against our error budget like a broken database.

So: `400` or `422` for "correct it first", `401` and `403` for identity and rights, `409` for a conflict, `429` with `Retry-After` for "later", `503` for "our fault, try again". Plus a stable error code that a program can read.

Lessons: [API design](01-fundamentals/10_api_design.md), [Resilience patterns](01-fundamentals/12_resilience_patterns.md)
</details>

**Q16. The product manager writes: "Limit the API to 100 requests per minute." What is missing?**

<details><summary>Answer</summary>

- **Per whom?** Per account, per key or per IP address? With an IP address, a whole office shares one limit.
- **How large may a burst be?** 100 in the first second, or spread out? A token bucket states both: the rate and the capacity.
- **Do all requests count the same?** An export may cost as much as 50 reads.
- **What does the client see?** `429`, with `Retry-After`.
- **What happens when the counter store is down?** For a normal API I let requests pass with a rough local limit; for login attempts I stay strict.
- **Who is hit?** I run the rule for a week in shadow mode, where it only logs.

Lesson: [Rate limiting](01-fundamentals/11_rate_limiting.md)
</details>

**Q17. A user changes `/invoices/17` to `/invoices/18` in the address bar and sees another company's invoice. What went wrong?**

<details><summary>Answer</summary>

The login was checked, but not the right to *this object*. Authentication asks "who are you?", authorisation asks "may you do this to this invoice?". The check belongs in the service that owns the invoices, on every request. The company comes from the session, never from the request.

I would add a second layer: every query contains the tenant, and row-level security in the database enforces it. Random IDs make guessing harder, but they are not a protection. An automatic test should try the access across customers on every endpoint. And I would check the logs for who has already seen what.

Lessons: [Security fundamentals](01-fundamentals/14_security_fundamentals.md), [API design](01-fundamentals/10_api_design.md)
</details>

**Q18. Users say: "Sometimes it is slow." In which order do you use metrics, traces and logs?**

<details><summary>Answer</summary>

**Metrics first:** is it true, since when, and for whom? I look at p50 and p99 together. If only the p99 has moved, a minority is affected, and I split it by endpoint, region, instance and version.

**Then traces:** I open a few slow requests and compare them with fast ones. A trace shows *where* the time goes, for example 900 of 1,000 ms waiting for a database connection.

**Then logs:** the lines with the same trace ID say *why*, such as "pool exhausted, export job 81 holds 30 connections".

Lesson: [Observability](01-fundamentals/13_observability.md)
</details>

**Q19. Users upload 200 MB videos through your app servers, five uploads per second. What is the problem, and what do you change?**

<details><summary>Answer</summary>

Five per second sounds harmless, but it is 1 GB per second, or **8 Gbit/s** in, and the same amount out again to the storage. On a 20 Mbit/s line one upload takes 80 seconds, so 400 uploads are open at any moment. Every deployment cuts them off.

I let the servers handle only the permission. The client asks for an upload, gets signed URLs, sends the file in parts directly to object storage and repeats only failed parts. A status row in the database goes from "uploading" to "ready". Workers do the processing behind a queue.

Lesson: [Storage and data platforms](01-fundamentals/15_storage_and_data_platforms.md)
</details>

---

## Intermediate

**Q20. Reads grow 10 times, writes stay the same. What do you change, in which order, and why?**

<details><summary>Answer</summary>

Assume 3,000 reads per second become 30,000. I go from cheap to expensive:

1. **Look at the top queries.** A missing index or an N+1 loop (one extra query per row) may be half of the load.
2. **Public content** goes to the browser and the CDN and never reaches me.
3. **Cache-aside** for hot objects. With 90 % hits the database sees 3,000 per second again, the same as today.
4. **Read replicas** for what can't be cached, and to survive a failure.
5. More app servers, which is simple because they are stateless.

I don't shard: sharding is for writes and size, and neither has changed. The new risk is the cache itself, so I plan for its failure.

Lessons: [Caching](01-fundamentals/04_caching.md), [Databases](01-fundamentals/06_databases_in_system_design.md), [CDN](01-fundamentals/05_cdn_and_edge.md)
</details>

**Q21. Now the opposite: writes grow from 400 to 4,000 per second, and reads stay the same.**

<details><summary>Answer</summary>

4,000 is at the limit of one relational node, and caches and replicas don't help: every replica repeats every write. First question: a peak or permanent?

- **Peak:** a queue in front, and workers that write in batches.
- **Permanent:** write less. Collect many small events into one row or file, drop unused indexes, move clicks and logs into a log and a columnar store.
- **Still too much:** give groups of tables their own servers.
- **Last:** shard the one table that is too big, with a key that appears in its main query.

Changing *what* is written often saves more than changing the database.

Lessons: [Databases](01-fundamentals/06_databases_in_system_design.md), [Partitioning](01-fundamentals/07_replication_partitioning_consistent_hashing.md), [Queues](01-fundamentals/09_message_queues_and_streaming.md)
</details>

**Q22. "What breaks first at ten times the load?" How do you answer this for any design?**

<details><summary>Answer</summary>

I walk along the request path and compare *load × 10* with the capacity of each box. Example: 6,000 requests, 20,000 cache operations and 800 database writes per second.

- App servers: 60,000 requests. Add copies; no new idea needed.
- Cache: 200,000 operations. More than one node, but keys split easily.
- Database: 8,000 writes. More than one node can take, and splitting it is hard. **This breaks first.**

Then I name what more machines *don't* cure: a hot key, one partition that must keep order, a payment provider's quota, the time a backup takes. These are usually the better answer.

Lessons: [Estimation](01-fundamentals/01_estimation_and_latency_numbers.md), [Partitioning](01-fundamentals/07_replication_partitioning_consistent_hashing.md)
</details>

**Q23. Redis dies at peak: 40,000 reads per second, 95 % hit ratio. Describe the next minute, and what you should have prepared.**

<details><summary>Answer</summary>

The database normally sees 2,000 reads per second. Now it gets 40,000, four times what it can do. Queries slow down, connections run out, clients retry, and soon writes fail too, although they never needed the cache.

Prepared in advance:

- a **replica** of the cache with automatic failover;
- a **small cache in each app server** for the hottest keys, and only one rebuild per key at a time;
- a **limit on database queries in progress**: serve a part of the readers well, and give the others an old copy or a quick `503`;
- a **warm-up** before the new cache gets full traffic.

"If the cache fails, we read from the database" is not a fallback here. It is the outage.

Lessons: [Caching](01-fundamentals/04_caching.md), [Resilience patterns](01-fundamentals/12_resilience_patterns.md)
</details>

**Q24. A customer changes the address, but the next page shows the old one. Where can the old copy come from?**

<details><summary>Answer</summary>

First I check the source of truth. If the database is right, I follow the read path backwards:

- a **replica** that lags behind;
- the **shared cache**: the key wasn't deleted, or a slow reader wrote the old value back;
- the **memory of one app server**: then the error comes and goes between requests;
- the **browser or CDN**, if a private page was cached by mistake;
- a **copy in another service**, whose events are late or stuck in a dead-letter queue.

And maybe it isn't a bug: an old order must keep the address it was sent to. For the user's own data, I read from the primary shortly after a change.

Lessons: [Caching](01-fundamentals/04_caching.md), [Replication](01-fundamentals/07_replication_partitioning_consistent_hashing.md), [Microservices](01-fundamentals/18_microservices_and_architecture_patterns.md)
</details>

**Q25. You partition an invoicing product for companies. The largest customer owns 30 % of the data. Which key?**

<details><summary>Answer</summary>

`tenant_id`, with the date as the sort key. Every query contains the tenant, its rows change together, and customers stay apart. An invoice ID would spread perfectly, but "my latest invoices" would ask every partition. The date would send all of today's writes to one place.

The price is the giant: 30 % of everything in one partition, no matter how many nodes I add. For such customers I use `(tenant_id, bucket)` with, say, 16 buckets, or a directory that gives them their own nodes. Their list page then merges 16 short lists. I prepare this before the contract is signed, not after.

Lesson: [Replication and partitioning](01-fundamentals/07_replication_partitioning_consistent_hashing.md)
</details>

**Q26. You grow from 10 to 100 shards. Which queries get better, and which get worse?**

<details><summary>Answer</summary>

Queries **with** the shard key touch one shard. They get ten times the capacity at the same latency.

Queries **without** it must ask all shards and wait for the slowest. If each shard is slow in 1 % of the cases, 1 − 0.99¹⁰ = 10 % of these queries were slow before. With 100 shards it is 1 − 0.99¹⁰⁰ = **63 %**. They gain no capacity either, because each query occupies every shard.

So before growing I look for such queries. The usual cure is a second copy with another key, filled from the change stream, or a search or analytics store.

Lessons: [Partitioning](01-fundamentals/07_replication_partitioning_consistent_hashing.md), [Observability](01-fundamentals/13_observability.md)
</details>

**Q27. Choose the weakest consistency that is still good enough: a like counter, my own profile change, a new user name, question and reply, a transfer between two accounts.**

<details><summary>Answer</summary>

- **Like counter:** eventual. Nobody notices ten seconds.
- **My own change:** read-your-writes. Others may see it later.
- **User name:** linearizable for that one name. Two people ask at once and only one may win: a unique constraint or a conditional write.
- **Question and reply:** causal. Nobody should see the answer without the question.
- **Transfer:** a serializable transaction over both accounts.

The point is to choose per *operation*, not per system. Strong consistency costs up to a millisecond per write inside a region and about 150 ms between continents, so I spend it only where a wrong answer does harm.

Lesson: [Consistency, CAP and consensus](01-fundamentals/08_consistency_cap_and_consensus.md)
</details>

**Q28. Two people click on the last seat in the same second. How do you make sure that only one gets it?**

<details><summary>Answer</summary>

Checking and taking must be **one step**. I use a conditional update: "set the seat to *held* until 10:15, where it is free or its hold has expired". One changed row means it is yours; zero means it is gone. The hold ends by itself, even if the cleanup job is dead.

A row lock works too, but I must not keep it while somebody types a card number. A unique constraint on event and seat stays as the last safety net.

What doesn't work: reading "free" and then writing. A lock in Redis alone is risky as well, because it can expire while its holder is frozen.

Lesson: [Consistency and consensus](01-fundamentals/08_consistency_cap_and_consensus.md) · Practice: [DP-05](03-assignments/DP-05_ticket_booking_ticketmaster.md)
</details>

**Q29. Idempotency key, unique constraint, fencing token: what do they have in common, and when do you use which?**

<details><summary>Answer</summary>

All three make a late or repeated action harmless.

- An **idempotency key** names an *intention*: "this order". Whoever repeats it sends the same key.
- A **unique constraint** is the mechanism that lets the database refuse the second attempt, even when both arrive together.
- A **fencing token** is a growing number that names the *current owner* of a task. The storage rejects an old owner that wakes up late.

The first two answer "was this done already?", the third "are you still allowed to do it?". A job scheduler needs all of them: a unique row per planned run, a token for the worker, and the run ID as key for the mail provider.

Lessons: [Consistency](01-fundamentals/08_consistency_cap_and_consensus.md), [API design](01-fundamentals/10_api_design.md) · Case: [Job scheduler](02-case-studies/12_distributed_job_scheduler.md)
</details>

**Q30. Rate limiter, load shedding, bulkhead, circuit breaker: tell one story in which each has its own job.**

<details><summary>Answer</summary>

It is sale day in a shop.

- A partner's faulty script sends 50 times its normal rate. The **rate limiter** stops this *one client* with `429`.
- Then all customers arrive, each within the limit, and together they are too many. **Load shedding** refuses the least important requests, such as crawlers and recommendations, with `503`.
- The courier service becomes slow. The **bulkhead** allows at most 40 open calls to it, so the other pages keep their threads.
- It stays slow. The **circuit breaker** stops calling, and the page shows "3 to 5 working days".

The first two protect us from our callers, the last two from our dependencies.

Lessons: [Rate limiting](01-fundamentals/11_rate_limiting.md), [Resilience patterns](01-fundamentals/12_resilience_patterns.md)
</details>

**Q31. A page has 800 ms. It calls A (99.9 % of the answers within 150 ms) and then B (within 400 ms). May both calls be retried once?**

<details><summary>Answer</summary>

I use these values as timeouts. In the worst case both calls fail once: 2 × 150 + 2 × 400 = 1,100 ms. That doesn't fit. If only A is retried, the worst case is 300 + 400 = 700 ms, which leaves 100 ms for the pause and our own work. For B I prepare a fallback instead.

If A and B don't need each other, I call them in parallel. Then B alone, with a retry, would fill the 800 ms, so B still gets no second attempt. In all cases I pass the *remaining* time on, so that nobody works for a user who has gone.

Lesson: [Resilience patterns](01-fundamentals/12_resilience_patterns.md)
</details>

**Q32. A dismissed employee must be locked out within one minute. Your access tokens are JWTs that live for an hour, and twelve services check them.**

<details><summary>Answer</summary>

A signed token is valid until it expires, so today the answer is "within an hour". Options:

1. **Tokens of one minute.** With 60,000 active users that is 1,000 renewals per second: possible, but it only moves the lookup.
2. **A list of revoked tokens** in every service: small, but now each service holds state again.
3. **A session at the gateway.** It looks up the session in about 0.5 ms and passes a very short internal token on to the twelve services.

I take the third: deleting one entry ends the access at once, and the services stay simple. I also close open WebSockets and keep signed download links short, because they ignore the session.

Lesson: [Security fundamentals](01-fundamentals/14_security_fundamentals.md)
</details>

**Q33. At noon marketing runs reports, and the shop becomes slow. They also ask for the reports "in real time". What do you do?**

<details><summary>Answer</summary>

**Today:** a time limit for report queries, and a separate replica for them. A report reads millions of rows and pushes the shop's hot pages out of memory.

**Lasting:** a nightly export into a columnar store. Reports touch many rows but few columns, which is exactly what that layout is good at.

**Real time:** I ask what somebody will *do* with a number that is one minute old. If the answer is "look at it in the morning meeting", a job every 15 minutes is generous. A stream runs day and night and needs rules for late events and people on call. It pays off when an action follows within minutes, such as stopping a fraud.

Lessons: [Storage and data platforms](01-fundamentals/15_storage_and_data_platforms.md), [Batch and stream](01-fundamentals/16_batch_and_stream_processing.md)
</details>

**Q34. One counter gets 50,000 increments per second during a live event. How do you store it?**

<details><summary>Answer</summary>

Not as one update per event. A relational node takes a few thousand writes per second, and here all of them wait for the lock of the *same row*. One Redis key could just carry it, but half of that node's capacity would be gone, and sharding doesn't split a single key.

So I **collect first**. The 50 app servers that receive the traffic count in memory and send one sum per second: 50 writes per second. The number is a second old, and a crash loses a second of counts. If each event is worth money, I also write the events to a log and calculate the exact number later. The live number is for the eyes, the log is for the invoice.

Lesson: [Partitioning: hot spots](01-fundamentals/07_replication_partitioning_consistent_hashing.md) · Case: [Video streaming](02-case-studies/07_video_streaming_platform.md)
</details>

**Q35. A million people follow a football score. Do they poll, or do you push over WebSockets?**

<details><summary>Answer</summary>

The answer is the same for everybody and changes rarely, so polling is better than its reputation. One million clients asking every 5 seconds are 200,000 requests per second, but a CDN with a lifetime of one second answers nearly all of them. My origin sees about one request per second and match. The score is at most about 6 seconds old.

WebSockets would need at least five connection servers with 200,000 connections each, a million messages per goal, and a plan for the moment when a server dies and everybody reconnects. I would accept that if the delay must be below a second or if users also send, as in a chat.

Lesson: [CDN and edge](01-fundamentals/05_cdn_and_edge.md) · Case: [Chat](02-case-studies/05_chat_and_messaging.md)
</details>

**Q36. You want to rename a database column while 20 servers are running. How many steps is that?**

<details><summary>Answer</summary>

More than one, because in a rolling deployment old and new code run at the same time.

1. Add the new column.
2. Release code that writes both columns and still reads the old one.
3. Copy the old rows in small batches.
4. Release code that reads the new column.
5. Stop writing the old one, and drop it some days later.

Until step 5 I can go back at any time. The pattern is called *expand, migrate, contract*, and the same rule holds for API fields and for events in a log: add first, remove last. Often the honest answer is that a prettier name isn't worth five steps.

Lessons: [Load balancing: deployments](01-fundamentals/03_load_balancing_and_proxies.md), [API design](01-fundamentals/10_api_design.md)
</details>

**Q37. A team of eight plans 30 microservices for a new product. Argue against it, with numbers.**

<details><summary>Answer</summary>

- **Availability:** a page that needs six services with 99.9 % each works 0.999⁶ = 99.4 % of the time. That is 52 hours of failure per year instead of 9.
- **Latency:** 40 calls one after the other cost 20 ms for the network alone. As function calls they cost practically nothing.
- **Work:** almost four services per person, each with a pipeline, alerts, updates and somebody on call.

And the main benefit, teams that release independently, doesn't exist with one team. I propose *one* program with clear modules and separate tables. We extract a module when it needs different scaling, or when a second team owns it.

Lesson: [Microservices and architecture patterns](01-fundamentals/18_microservices_and_architecture_patterns.md)
</details>

**Q38. The invoice job runs on three servers for safety. This night every customer got three invoices. Fix it.**

<details><summary>Answer</summary>

"Run it on one server only" stops the bug and brings back the single point of failure.

- **One run per night:** all three servers try to insert the row `(invoices, 2026-12-26)`. A unique constraint lets one win.
- **A dead winner:** the claim is a lease that must be renewed. If it runs out, another server takes over with a higher token.
- **Safe repetition:** the second server may start in the middle. So each invoice has the unique key (customer, month), and the mail provider gets the same key.

With the last point, even three parallel runs would be harmless.

Lesson: [Consistency and consensus](01-fundamentals/08_consistency_cap_and_consensus.md) · Case: [Job scheduler](02-case-studies/12_distributed_job_scheduler.md)
</details>

**Q39. A shop with 300,000 products searches with `LIKE '%word%'`, and it is slow. Do you add a search engine?**

<details><summary>Answer</summary>

Not as the first step. `LIKE` with a leading `%` reads every row. The full-text index of the database solves that, is good enough for a few million documents, and shows a change at once.

I add an engine when I can name what is missing: facets, synonyms, better ranking, or so many searches that they disturb the orders. I also name the price. The engine is a second copy, so it needs a stream of changes, it is a second or more behind, and I must be able to rebuild it. The price at checkout always comes from the database, never from the index.

Lesson: [Search systems](01-fundamentals/17_search_systems.md)
</details>

---

## Advanced

**Q40. All servers are in Europe, and users in Asia complain. Give me the steps from cheap to expensive, and say where you stop.**

<details><summary>Answer</summary>

1. **CDN.** Files come from nearby. Even a dynamic page improves, because the handshakes end at the edge: with 50 ms of server time, from about 500 to 230 ms on a new connection.
2. **Fewer round trips per page:** one call instead of five.
3. **App servers and a read replica in Asia.** Reads become local. Writes still travel 150 ms, and users must see their own changes.
4. **A home region per user.** Writes are local too, and the other region gets an asynchronous copy, so losing a region can lose some seconds.
5. **The same data writable in both regions.** Now I must resolve conflicts or pay about 150 ms per write.

I stop at the first step that meets the target. For most products that is step 2 or 3.

Lessons: [CDN and edge](01-fundamentals/05_cdn_and_edge.md), [Replication](01-fundamentals/07_replication_partitioning_consistent_hashing.md)
</details>

**Q41. Two active regions sell the same limited product, 1,000 pieces. How do you avoid selling 1,010?**

<details><summary>Answer</summary>

Two regions can't both decide about the same piece without talking to each other.

- **One home per product:** all purchases of it go to one region. Correct and simple; distant buyers wait 150 ms longer, once.
- **Split the stock:** 600 pieces for Europe, 400 for Asia, and each region decides locally. The last pieces may sit in the wrong region, so I move remainders in the background.
- **Oversell and apologise:** accept both orders and cancel ten. For some businesses that is the cheapest solution.

I take the split for a flash sale and the home region otherwise. If the regions lose contact, the split still sells safely. That is the CAP choice, made per product.

Lessons: [Consistency, CAP and consensus](01-fundamentals/08_consistency_cap_and_consensus.md), [Online shop and flash sales](02-case-studies/18_online_shop_and_flash_sales.md)
</details>

**Q42. A push message goes to 30 million users, and 5 % open the app within one minute. What happens, and what do you prepare?**

<details><summary>Answer</summary>

1.5 million people in 60 seconds are 25,000 requests per second. At 600 per server that is about 42 *additional* servers, and automatic scaling needs minutes to start them.

- **Spread the sending** over ten minutes: 2,500 per second, or about five servers. This is the cheapest fix.
- **Make the landing page static** and put it on the CDN. The personal part loads later and may be missing.
- **Protect the hot key:** everybody opens the same article, so only one request may rebuild its cache entry.
- **Start capacity before** the campaign, and tell the teams behind us.

Login codes use a separate lane, so that the campaign doesn't delay them.

Lessons: [Estimation](01-fundamentals/01_estimation_and_latency_numbers.md), [Caching](01-fundamentals/04_caching.md) · Case: [Notification system](02-case-studies/06_notification_system.md)
</details>

**Q43. What do cache expiry, midnight jobs, reconnecting WebSockets and retries have in common?**

<details><summary>Answer</summary>

In all four, many machines do the same thing at the same moment, because something synchronised them: a bulk load, a clock, a crash, an outage. The average load looks harmless, and the peak kills.

The cure is the same too: **randomness**. A lifetime of 300 seconds plus or minus 10 %. Jobs that may start "between 0:00 and 0:30". 20,000 clients that reconnect within a random 30 seconds are 670 per second instead of 20,000 at once. Retries with full jitter.

Where I can't spread the load, I limit it: one rebuild per key, a retry budget, a queue in front of the workers. In a review I search for every timer and ask what else starts at that moment.

Lessons: [Caching](01-fundamentals/04_caching.md), [Resilience patterns](01-fundamentals/12_resilience_patterns.md) · Case: [Job scheduler](02-case-studies/12_distributed_job_scheduler.md)
</details>

**Q44. Move a 2 TB table to a new sharded store without downtime, and with a way back.**

<details><summary>Answer</summary>

1. **Copy:** take a snapshot at a known log position. At a gentle 100 MB/s it needs about 5.6 hours.
2. **Catch up:** stream all changes since that position. The application doesn't write to both stores itself, because a crash between the two writes would make them differ.
3. **Compare:** counts and checksums, then *shadow reads*: ask both, answer from the old one, log the differences.
4. **Move the reads:** 1 %, 10 %, 100 %.
5. **Move the writes,** shard by shard, with a pause of seconds. At every moment exactly one store is the truth.
6. **Keep the way back:** stream changes in the other direction for some weeks, then delete the old table.

The hard part is step 5, so I rehearse it.

Lessons: [Databases](01-fundamentals/06_databases_in_system_design.md), [Partitioning](01-fundamentals/07_replication_partitioning_consistent_hashing.md), [Queues: change streams](01-fundamentals/09_message_queues_and_streaming.md)
</details>

**Q45. Customers pay per API call. Design the counting so that nobody pays twice.**

<details><summary>Answer</summary>

Not with the rate limiter's counters: they are fast and may be lost. Billing needs durable facts.

Each served call creates an **event with a unique ID**, the customer and the time of the call. The server appends it to a local file, and an agent sends it to a log, at least once. A job sums per customer and hour, by *event time*, ignores IDs it has seen, and **overwrites** the hourly row instead of adding to it. So it can run again after a crash. Late events go into a correction on the next invoice.

I keep the raw events, so every invoice can be explained, and a nightly recount compares the sums. If a server loses its disk, some calls are never billed. I would agree with the business that this beats billing twice.

Lessons: [Queues](01-fundamentals/09_message_queues_and_streaming.md), [Rate limiting](01-fundamentals/11_rate_limiting.md), [Batch and stream](01-fundamentals/16_batch_and_stream_processing.md)
</details>

**Q46. One customer causes 60 % of the traffic, and all the others become slow. What do you do today, and what this quarter?**

<details><summary>Answer</summary>

**Today:** limit this customer's requests *in progress*, not only the rate, because a few slow exports can hold all connections. Move the heavy jobs into the night. And talk to them: it may be a faulty loop.

**This quarter:** find out what is shared. One connection pool: give each customer a maximum share. One queue: take jobs in turn per customer, so that 100,000 jobs of one don't block a single job of another. One partition: give the giant its own, or split it. In the end, large products run several complete copies of the system (*cells*), so that a problem hits only the customers of one cell.

And if they pay for that load, it isn't abuse. It is a capacity plan that we don't have.

Lessons: [Rate limiting](01-fundamentals/11_rate_limiting.md), [Resilience patterns](01-fundamentals/12_resilience_patterns.md), [Partitioning](01-fundamentals/07_replication_partitioning_consistent_hashing.md)
</details>

**Q47. Your database takes 700 writes per second today, and the load doubles every year. You measured a limit of 5,000. When do you start sharding?**

<details><summary>Answer</summary>

The load goes 700, 1,400, 2,800, 5,600: the limit is reached in less than three years. My signal is *half* of the limit, 2,500 per second, and we get there in about 1.8 years. The project itself takes many months. If I assume nine, we start in **about one year**, not today and not in three years.

Until then I climb the cheaper steps: remove unused indexes, move events and old rows out, give independent groups of tables their own servers. One thing I do today, because it is cheap now and painful later: I choose the shard key and put it into every large table.

Lesson: [Databases: before you shard](01-fundamentals/06_databases_in_system_design.md)
</details>

**Q48. The requirement says: "Five continents, strongly consistent, always available, every write under 50 ms." How do you react?**

<details><summary>Answer</summary>

With a number, not with "impossible". A round trip between continents takes about 150 ms. A strongly consistent write must hear from a majority of the copies, so with copies on five continents it can't finish in 50 ms. And if a continent is cut off, it must either refuse writes or risk a contradiction. That is CAP, and money doesn't change it.

Then I ask **which operation** needs which property. Profile and settings: a home region per user, 1 ms, with copies elsewhere that are a little old. Unique user names: accept 150 ms, since it happens once per user. View counters: always available, eventually equal. Usually only one or two operations are left that really need the expensive promise.

Lessons: [Consistency, CAP and consensus](01-fundamentals/08_consistency_cap_and_consensus.md), [How to approach system design](01-fundamentals/00_how_to_approach_system_design.md)
</details>

**Q49. All dashboards are green, every service meets its p99 target, and users still complain. How is that possible?**

<details><summary>Answer</summary>

- **Fan-out:** a page that needs 30 calls, each slow in 1 % of the cases, is slow in 26 % of the cases.
- **The wrong place:** we measure at the server. Requests that never arrive, slow networks and slow rendering are invisible there.
- **The wrong arithmetic:** averages, or averaged percentiles.
- **Mixed groups:** one country, one large customer or one app version suffers and disappears in the total.
- **Fast errors:** refused requests are quick and make the latency look better.

I would define one objective for the *user's journey*, such as "checkout works and takes less than two seconds", measure it in the app, and split it by region and version.

Lesson: [Observability](01-fundamentals/13_observability.md)
</details>

**Q50. "Add an AI summary of the reviews to every product page." The page has 2,000 views per second, and the model needs 5 seconds. Design it.**

<details><summary>Answer</summary>

Calling the model for each view would mean 2,000 × 5 = 10,000 answers in progress, and users who wait. It is also pointless, because the summary is the same for every visitor.

So I calculate it **when reviews change**, not when somebody looks. One million products, each renewed once a week, are 1.4 calls per second, or about 7 in progress. A queue feeds the workers, the result is stored with the product and cached like any other text. If the model is down, the old summary stays, or the box is missing.

Reviews are written by strangers, so they may contain instructions for the model. It gets no tools and no private data, and its output is treated as untrusted text. A daily token budget limits the bill.

Lessons: [Caching](01-fundamentals/04_caching.md), [Queues](01-fundamentals/09_message_queues_and_streaming.md) · Case: [LLM platform](02-case-studies/14_llm_application_platform.md)
</details>

**Q51. An attacker has taken over one of your internal services. What decides how bad it is?**

<details><summary>Answer</summary>

What that service may do.

- **Identity:** does it have its own short-lived credentials, or a password that ten services share?
- **Rights:** the others must check whether *this service* may call *this endpoint*. "It comes from the private network" is not a check.
- **User context:** if the user's identity travels with the call, a hacked service can't simply ask for everybody's data.
- **Data:** its own database account sees only its own tables.
- **The way out:** outgoing connections only to known addresses make stealing data harder.
- **Evidence:** an audit log that the service itself can't change.

In the first hour I cut off its identity, replace every secret it could read, and use the log to find out what it touched.

Lesson: [Security fundamentals](01-fundamentals/14_security_fundamentals.md)
</details>

**Q52. You have two engineers and six weeks. What do you leave out of the design, and what never?**

<details><summary>Answer</summary>

**Left out,** each with the signal that would bring it back: microservices (several teams), sharding (half of the write limit), Kafka (several independent consumers), a second region (a contract that demands it), a search engine (a named missing feature).

**What remains:** one modular program on three servers, one managed relational database with a standby, object storage, a CDN, and a jobs table instead of a message broker.

**Never left out:** permission checks on every object, a backup that was restored once as a test, timeouts on every call, idempotency wherever money moves, and one alert that notices when users can't work. These are cheap now and very expensive to add after the first accident.

Lessons: [How to approach system design](01-fundamentals/00_how_to_approach_system_design.md), [Microservices](01-fundamentals/18_microservices_and_architecture_patterns.md), [Queues](01-fundamentals/09_message_queues_and_streaming.md)
</details>

---

## More systems

IDs and clocks, several regions, and the case studies 15 to 22. The easier questions come first.

**Q53. Why should a phone upload a photo directly to object storage instead of sending it to your API?**

<details><summary>Answer</summary>

Because my API servers would only carry bytes. 600 uploads per second of 2 MB at 5 Mbit/s keep about 1,900 connections open for more than 3 seconds each, and an upload peak would slow down all other requests. So the API only checks the user and signs an address: this method, this key, this size, valid for 15 minutes. Object storage checks the signature itself.

The price is a second step: the file arrives without my code seeing it. So it goes to a separate bucket, a worker checks it and writes its own result to the bucket that the CDN reads, and the photo becomes visible only after that.

Lessons: [Photo sharing: Instagram](02-case-studies/15_photo_sharing_instagram.md), [CDN and edge](01-fundamentals/05_cdn_and_edge.md)
</details>

**Q54. A video call and a live stream both send video over the internet. Why does one use UDP and the other HTTP?**

<details><summary>Answer</summary>

Because of the allowed delay. In a conversation, a picture that comes 300 ms late is useless, so there is no point in waiting for it. TCP, and HTTP on top of it, would hold back everything new until the lost packet has arrived again. With UDP the app skips the hole, or asks for the one packet if there's still time.

A live stream may be seconds late. So the video is cut into files, lost packets are simply sent again, and the most important advantage comes for free: an ordinary CDN can cache the files and deliver them to a million viewers. In a call nobody else wants my packets, so a cache would have nothing to do.

Lesson: [Live video: Zoom and Twitch](02-case-studies/16_live_video_zoom_and_twitch.md)
</details>

**Q55. How does a map app show the whole world on a phone without downloading it?**

<details><summary>Answer</summary>

The map is cut into square tiles. On zoom level 0 the world is one tile, and each level divides every tile into four, so level z has 4^z tiles. The phone calculates from its position and zoom level which tiles the screen needs, usually fewer than ten, and asks for them by z, x and y. All users get the same files, so a CDN answers nearly everything.

Modern maps send vector tiles: lines and names as coordinates, and the phone draws them. They are small, stay sharp between two levels, and work for each language and for dark mode. Traffic colours are a separate small layer, because they change each minute and the map doesn't. A new map version gets new addresses, so old tiles may stay in the caches.

Lesson: [Maps and navigation](02-case-studies/17_maps_and_navigation.md)
</details>

**Q56. Why does a shop store "on hand" and "reserved" as two numbers, and not just "available"?**

<details><summary>Answer</summary>

Because they change for different reasons. `on_hand` is what lies in the warehouse: it changes when goods arrive, leave or are counted. `reserved` is what open orders have been promised: it changes with orders, cancellations and expired holds. `available` is the difference.

With only one number I can't explain a mismatch: if the shelf has 12 units and the system says 9, is that a theft in reverse or three open orders? With two numbers the shelf can be compared with `on_hand` at any time, and a job can compare `reserved` with the sum of the open reservations. Both checks find bugs that customers would find otherwise.

Lesson: [Online shop and flash sales](02-case-studies/18_online_shop_and_flash_sales.md)
</details>

**Q57. Why does a system that bills clicks keep the raw events, although it stores the sums anyway?**

<details><summary>Answer</summary>

Because the sums are results of events *and* rules, and the rules will change or contain errors. With the raw events I can calculate any day again: after a bug, after a new rule against fraud, or if a customer asks for proof. A sum alone can't be checked or repaired, because nobody can see whether it contains an event twice.

It also allows two speeds. A stream gives a provisional number within a minute, and the next day a recount of the closed files writes the final one. Invalid events are marked with a reason and never deleted. 1 billion clicks of 500 bytes are 183 TB per year, which is little for object storage.

Lessons: [Ad clicks and top-k](02-case-studies/19_ad_clicks_and_top_k.md), [Batch and stream processing](01-fundamentals/16_batch_and_stream_processing.md)
</details>

**Q58. What is the difference between a zone and a region, and which failures does each one cover?**

<details><summary>Answer</summary>

A region is a place, for example Frankfurt. It consists of several zones: separate data centres with their own power and network, about one millisecond apart. Because they are so close, I can copy each write synchronously and switch automatically, without losing data. So several zones cover the common failures: a machine, a rack, a whole building.

Regions are tens to hundreds of milliseconds apart. A second region covers rare events that hit a whole place, and it brings data closer to far users. But copies are usually asynchronous, so a failover can lose the last seconds. My default is one region with three zones, and backups in another region.

Lessons: [Systems in several regions](01-fundamentals/20_multi_region_systems.md), [Availability](01-fundamentals/02_scalability_availability_reliability.md)
</details>

**Q59. Which data structures do you need for an order book, and what does each operation cost?**

<details><summary>Answer</summary>

Three structures. First, for each side a map from price to a queue of orders, oldest first: this gives time priority. Second, something that finds the best price: a heap, a sorted tree, or an array with one place per price step and a pointer to the best one. Third, a dictionary from order ID to the order, because most messages are cancels, and a cancel names only the ID.

Adding an order to an existing price is O(1), at a new price O(log P) with a heap or tree, where P is the number of different prices. Cancelling is O(1), if the queue is a linked list or the order is only marked as empty. Matching costs O(1) per trade, plus finding the next price when a level becomes empty. Prices are integers in the smallest unit, never floating-point numbers.

Lessons: [Stock exchange](02-case-studies/20_stock_exchange.md), [its lab](02-case-studies/20_stock_exchange_lab.ipynb)
</details>

**Q60. How does a log like Kafka find a record by its offset without an index entry for each record?**

<details><summary>Answer</summary>

A partition is stored in files called segments, and the name of a file is the offset of its first record. So the right file is the one with the largest name that isn't above the wanted offset. Next to each file lies a small index with one entry per 4 KB of data: offset and position. A binary search gives the last entry before the wanted record, and from there the broker reads forward a few records.

The index stays small enough for memory, about 2 MiB for a segment of 1 GiB, and the short scan costs nothing, because the data comes in one block from the disk. It works because records are only added at the end and never changed.

Lessons: [Distributed message queue](02-case-studies/21_distributed_message_queue.md), [its lab](02-case-studies/21_distributed_message_queue_lab.ipynb)
</details>

**Q61. Why does an object store keep the metadata apart from the data?**

<details><summary>Answer</summary>

They have opposite needs. The metadata is small, changes often, must be exactly right, and is asked by name and by range. That is a job for a partitioned database with a majority protocol. The data is a thousand times larger, never changes, and only needs cheap space and long sequential reads. That is a job for simple servers full of disks.

The separation also gives a clear moment of truth. First the bytes are written, then one row is committed, and only then the object exists. And it makes repair cheap: between the object row and the disks there is a container, so when a disk dies, only the row of each container changes, and not the rows of millions of objects.

Lesson: [Object storage](02-case-studies/22_object_storage.md)
</details>

**Q62. "Content must disappear after 24 hours" and "we must keep invoices for ten years": what do these two requirements have in common?**

<details><summary>Answer</summary>

Both are rules about the *lifetime* of data, and both go wrong if I leave them to the storage alone. Automatic deletion is late (a TTL in a database can take days, a lifecycle rule works in whole days), and it doesn't know about copies in caches, search indexes and backups.

So I separate two questions. *Who may see it now?* is a check when reading, exact to the second. *When do the bytes go away?* is a background job with a generous deadline, a list of all places where copies live, and a metric "oldest item that should be gone". For invoices the same metric works the other way round: a lock against deletion, and a test that an old invoice can still be opened.

Lessons: [Photo sharing: Instagram](02-case-studies/15_photo_sharing_instagram.md), [Storage and data platforms](01-fundamentals/15_storage_and_data_platforms.md)
</details>

**Q63. You spread a hot key over 64 buckets. What did you make worse, and how do you limit the damage?**

<details><summary>Answer</summary>

Writes are now spread, but every question about the whole key must read 64 places: the sum, the list, "does it exist?" if I don't know the bucket. So I choose the bucket by something that the common question already knows. For likes that is the user: "did Ana like photo 7?" still reads one bucket, and a second like by Ana meets the first one there. Only the rare question "who liked it?" reads all 64.

Two more rules. Only hot keys get buckets, so the number is stored with the object. And when I raise the number later, I must still look into the old bucket, otherwise uniqueness breaks. For the sum I don't read the buckets at all: a job adds up the changes and stores the result.

Lessons: [Photo sharing: Instagram](02-case-studies/15_photo_sharing_instagram.md), [Partitioning](01-fundamentals/07_replication_partitioning_consistent_hashing.md)
</details>

**Q64. Eight people are in a video call. Compare the upload of each person in a mesh and with an SFU, at 1.5 Mbit/s per video. What does the SFU cost instead?**

<details><summary>Answer</summary>

Mesh: seven copies, 10.5 Mbit/s up for everybody. Many connections can't do that, and the phone gets hot. With an SFU each person sends once, 1.5 Mbit/s, or about 2.2 if the phone sends three sizes (simulcast).

The cost moves to the server. Without sizes it would send 8 × 7 × 1.5 = 84 Mbit/s. With sizes, each person gets one large picture and six small ones of 0.15: 2.4 Mbit/s, so about 19 Mbit/s for the meeting. The server only copies packets, so one machine handles thousands of people. It also becomes a point of failure, so the list of participants must be stored outside of it.

Lesson: [Live video: Zoom and Twitch](02-case-studies/16_live_video_zoom_and_twitch.md)
</details>

**Q65. A stream is 20 seconds behind reality. The product manager wants 3. Where do you look first, and what will it cost?**

<details><summary>Answer</summary>

First at the distance that the player keeps from the end of the list. With 6-second segments it is three segments, 18 of the 20 seconds. Everything else (encoding, transcoding, network) is one or two seconds.

Shorter segments of 2 seconds bring about 10. For 3 seconds I need low-latency HLS: segments are published in parts of a third of a second, the server holds a request until the next part exists, and the player keeps one second of distance. The cost: about 18 times more requests at the CDN, which must merge equal requests, and a reserve of only one second. So each short problem becomes visible. I'd offer it for channels with a chat, and keep the classic way for films and sport.

Lessons: [Live video: Zoom and Twitch](02-case-studies/16_live_video_zoom_and_twitch.md), [Video streaming platform](02-case-studies/07_video_streaming_platform.md)
</details>

**Q66. Dijkstra finds the fastest route. Why does no navigation service use it alone, and what do they do instead?**

<details><summary>Answer</summary>

Dijkstra visits every junction that is nearer to the start than the goal. On the road network of Western Europe with 18 million junctions that is on average 9 million visits and about 2 seconds. With tens of thousands of searches per second, this would need tens of thousands of cores. Searching from both ends halves the work, and A* helps a little more.

The large step is to prepare the map. A contraction hierarchy removes the junctions in the order of their importance and adds shortcuts where a fastest way would be lost. A query then only climbs from both ends to more important junctions, and visits some hundred. The weakness: shortcuts contain travel times, so new traffic means a new preparation. With live traffic I'd divide the map into cells and store for each cell a small table of times between its border junctions. A query crosses a cell in one jump, and a jam only changes the table of its cell. Queries take 1 to 2 ms, and new times for a continent are ready in less than a second.

Lessons: [Maps and navigation](02-case-studies/17_maps_and_navigation.md), [its lab](02-case-studies/17_maps_and_navigation_lab.ipynb), [Shortest paths](../08-dsa/16_shortest_paths_and_mst.ipynb)
</details>

**Q67. How do the positions of phones become a live arrival time, and what about privacy?**

<details><summary>Answer</summary>

Phones that navigate send their points in small groups. Map matching looks at the chain of points, not at single ones, and finds the most probable chain of roads, because GPS can't distinguish a motorway from the side road next to it. Two matched points give a speed. Per road and minute I take the median over all trips and mix it with the usual time for this hour: the more phones, the more weight for the live value.

The arrival time isn't the sum of the current times, because I reach the last road only in an hour. So I need a prediction for each road at the time when the car gets there. After the trip I know the truth, so I measure the share of bad promises, not only an average.

For privacy: a random number for each trip instead of the account, the first and last 500 metres are never sent, a speed is published only with several different trips, and raw points are deleted after a day. Removing the name alone isn't enough, because few people drive from this house to that office.

Lessons: [Maps and navigation](02-case-studies/17_maps_and_navigation.md), [Batch and stream processing](01-fundamentals/16_batch_and_stream_processing.md)
</details>

**Q68. One database row takes 200 updates per second, because each transaction holds its lock for 5 ms. Name three ways to sell faster, and what each one costs.**

<details><summary>Answer</summary>

First I ask how many units there are. 1,000 units are gone in 5 seconds, and then the row isn't my problem.

- **Shorter transactions.** Touch the hot row last, never call another service inside. From 5 to 2 ms means 500 per second. Free, so I do it first.
- **Split the stock into N rows.** N times faster. The cost appears at the end: some rows are empty while others still have units, so "sold out" needs a second look.
- **Group the requests.** One worker reserves for 50 customers in one transaction, 10,000 per second. The cost is a queue, some milliseconds of delay, and a worker that must be replaced when it dies.

A counter in memory would be faster still, but then the stock and the orders live in two systems without a common transaction. I use it only to say "certainly sold out".

Lessons: [Online shop and flash sales](02-case-studies/18_online_shop_and_flash_sales.md), [Transactions and concurrency](../02-core-cs/01-databases/11_transactions_and_concurrency.md)
</details>

**Q69. Product asks for "first come, first served" in a sale with 1,000 units and a million people. What do you answer?**

<details><summary>Answer</summary>

That it will be "first robot, first served". A program clicks within milliseconds, so all units are gone before the first person has moved a finger. And half a million clicks in one second have to be paid for.

I offer two alternatives. *A waiting room with random order:* everybody who is there at 12:00 gets a random place. It keeps the feeling of an event. *A draw before the sale:* people enter during a day, places are drawn, and the system reserves the units for the winners before the door opens. Speed is worth nothing, and only the number of accounts counts, so I check accounts: age, earlier purchases, one per card and address.

With 1,000 units for a million people I recommend the draw, and I publish afterwards how it was calculated.

Lessons: [Online shop and flash sales](02-case-studies/18_online_shop_and_flash_sales.md), [DP-05 Ticket booking](03-assignments/DP-05_ticket_booking_ticketmaster.md)
</details>

**Q70. Ten servers each send their top 100 searches, and you merge the lists. What can go wrong, and how do you repair it?**

<details><summary>Answer</summary>

If the searches are spread randomly or by region, an item that is on place 101 everywhere is in no list, although its sum may be the largest of all. The counts of the others are wrong too, because their clicks on servers where they missed the list aren't included.

I can check a result: an unseen item has at most the sum of the smallest counts of all lists. If this is below the count on place k, no unseen item can be missing. In general I avoid the problem: count each item on one server, by partitioning with a hash of the item, and then merging the lists is right. Or merge the full counters. If these are too large, I use a Count-Min sketch per server, because such tables can be added cell by cell. The same mistake exists in time: a top list for a day can't be built from lists for an hour.

Lessons: [Ad clicks and top-k](02-case-studies/19_ad_clicks_and_top_k.md), [its lab](02-case-studies/19_ad_clicks_and_top_k_lab.ipynb)
</details>

**Q71. In a stream job, one key gets 20 % of all events, and its worker can't follow. The job also has to remove duplicates. What do you change?**

<details><summary>Answer</summary>

I partition by something that is spread evenly and is the same for all copies of an event, so by the event ID. Then each worker removes the duplicates in its own part, exactly and without asking anybody. It adds up per key for ten seconds and sends one partial sum. A second stage is partitioned by key and adds the partial sums. With 32 workers the hot key causes 3 messages per second instead of 6,000. The price is ten seconds of delay.

Adding a random number to the key alone would spread the load too, but two copies of an event could land on different workers and would both be counted. And it works only for functions that can be added in stages: sums, counts, minimum, maximum. For the number of different users I'd send a HyperLogLog per worker instead of a number.

Lesson: [Ad clicks and top-k](02-case-studies/19_ad_clicks_and_top_k.md)
</details>

**Q72. An API returns the newest posts with `?after_id=…`, and the IDs are Snowflakes. Users report that a post is sometimes missing for ever. What happens, and how do you fix it?**

<details><summary>Answer</summary>

Snowflake IDs are sorted by time only roughly. The reader has already received ID 9,000. Then a post with ID 8,990 becomes visible: its worker's clock was some milliseconds behind, or its transaction was committed later than it was started. The reader asks for everything after 9,000 and never sees it.

Three fixes, from cheap to thorough. First, give out only posts that are older than a few seconds, so that late ones have arrived; the price is a small delay. Second, let the reader ask again with an overlap (the last 10 seconds) and ignore IDs it knows. Third, for consumers that must not miss anything, use a log whose position is assigned when the event is written, not when the ID was created. For a feed on a phone I take the first, for a payment export the third.

Lessons: [Unique IDs and clocks](01-fundamentals/19_unique_ids_and_clocks.md), [Message queues](01-fundamentals/09_message_queues_and_streaming.md)
</details>

**Q73. A colleague wants to replace all BIGINT keys with UUIDs "to be ready for sharding". The database has 40 million rows and grows by 10 % per year. What do you say?**

<details><summary>Answer</summary>

I ask what problem we have. 40 million rows with this growth fit on one node for many years, so sharding is not in sight, and the migration touches every table, index and client. That is a large risk for no benefit today.

If there is a real reason, for example objects that are created offline or in two regions, I would use UUIDv7 for *these* tables and not version 4, because random keys scatter the inserts over the whole index. Size is not my argument: 8 extra bytes × 40 million rows × 3 places are about 1 GB. A public random ID beside the internal number often solves the actual wish, which is not to show sequential numbers in links.

Lessons: [Unique IDs and clocks](01-fundamentals/19_unique_ids_and_clocks.md), [Databases in system design](01-fundamentals/06_databases_in_system_design.md)
</details>

**Q74. Your main region fails. The copy in the second region is two minutes behind. Do you switch?**

<details><summary>Answer</summary>

The question is what costs more: two minutes of lost writes, or the time until the region is back. So I need three facts: what kind of data is in those two minutes, whether it can be recovered from elsewhere (a queue, the payment provider, the apps of the users), and what the provider says about the duration.

For a social app I would switch after a few minutes. For a bank I would rather stop, or open the second region only for reading first. I write this rule down *before* the emergency, with a name of who decides. Afterwards I ask why the copy was two minutes behind: I want an alarm on the lag, and the valuable writes copied synchronously.

Lessons: [Systems in several regions](01-fundamentals/20_multi_region_systems.md), [Replication](01-fundamentals/07_replication_partitioning_consistent_hashing.md)
</details>

**Q75. You keep a second copy of a service by replaying the same log of events. After a week, the two copies differ. Where do you look?**

<details><summary>Answer</summary>

I look for inputs that aren't in the log. The usual ones: the clock, random numbers and generated IDs, the order of elements in a set or a hash map, the timing of several threads, answers of other services, and settings or program versions that differ between the machines. Each of them must become an event in the log, or disappear. The time, for example, is written into the event by the process that gives the numbers.

To find the place, both copies publish a checksum of their state every 10,000 events, for example. The first pair that differs gives me a small range. I replay this range in a test and compare after each event. I'd keep these checksums in operation afterwards, because a standby that is silently wrong is worse than none. And before each release I replay a real day with the old and the new version and explain every difference.

Lessons: [Stock exchange](02-case-studies/20_stock_exchange.md), [its lab](02-case-studies/20_stock_exchange_lab.ipynb)
</details>

**Q76. A service handles 1 million events per second in one thread, and the average load is 20,000. Users still complain about delays of several milliseconds. How can that be?**

<details><summary>Answer</summary>

The average hides bursts. If 2 events per microsecond arrive for 5 ms and the thread finishes 1, the queue grows to 5,000 events, and the last one waits 5 ms. Afterwards the queue needs another 5 ms to become empty, so events that arrive after the burst wait too. Over a whole second, this is invisible.

So I measure the delay per event, and look at p99 and p99.9 and at the longest queue per millisecond, not at the load per second. Then I can choose: make the work per event shorter, move everything out of the thread that isn't needed for the decision, divide the keys among more threads, or limit how much one client may send. I also check pauses that have nothing to do with the load: garbage collection, writing to disk in the same thread, or another program on the same core.

Lessons: [Stock exchange](02-case-studies/20_stock_exchange.md), [its lab](02-case-studies/20_stock_exchange_lab.ipynb)
</details>

**Q77. You run a topic with three copies. Which settings make sure that the failure of one server neither loses a confirmed record nor stops the writes?**

<details><summary>Answer</summary>

Three settings that belong together: three copies in three zones, `acks=all` in the producer, and `min.insync.replicas=2`. `acks=all` means that the leader confirms only when all copies that are in sync have the record. Alone it isn't enough, because the set of copies in sync can shrink to the leader. The minimum of two refuses writes in this case.

With a minimum of three, each restart of a broker would stop the writes. With one, a second failure loses confirmed data. If each broker is down for 0.1 % of the time, a minimum of two refuses writes for about 95 seconds per year, and a minimum of three for 26 hours. In addition, unclean leader election stays off, so that a copy that was behind can't become the leader.

Lesson: [Distributed message queue](02-case-studies/21_distributed_message_queue.md)
</details>

**Q78. Your team uses SQS for everything. When would you change to a log, and when not?**

<details><summary>Answer</summary>

I'd change when several teams need the same events, when somebody must read them again after a bug, or when the order per customer matters at high rates. In a log a reader is only a number, its offset, so the tenth reader costs network but no extra bookkeeping. With SQS, each reader needs its own queue with its own copies, usually behind SNS, and after processing the message is gone.

I'd stay with SQS for jobs that one worker does, above all if their durations differ. In a log a job of 20 minutes blocks everything behind it in its partition, and the number of partitions limits the workers. SQS keeps a state for each message, so a slow or broken message disturbs no other, and there's nothing to operate. Kafka's share groups offer the same model on top of a log, if a cluster is there already.

Lessons: [Distributed message queue](02-case-studies/21_distributed_message_queue.md), [Message queues and streaming](01-fundamentals/09_message_queues_and_streaming.md)
</details>

**Q79. You have three zones and want less than twice the space. Somebody proposes the erasure code 10 + 4. What do you answer?**

<details><summary>Answer</summary>

It needs 1.4 times the space and survives any four lost shards. But 14 shards in three zones means that one zone holds five. If that zone is gone, five are missing, and nothing can be read. 10 + 4 is a good code inside of one building.

For three zones, the number of parity shards must be at least the number of shards in the largest zone, plus the reserve I want during the outage. 6 + 3 or 10 + 5 survive a zone without any reserve. 10 + 8 puts six shards in each zone, survives the loss of a zone and two more disks, and needs 1.8 times the space, against 3.0 for three copies. With four zones it gets cheaper: 8 + 4 needs 1.5 and still has one in reserve.

Lessons: [Object storage](02-case-studies/22_object_storage.md), [Storage and data platforms](01-fundamentals/15_storage_and_data_platforms.md)
</details>

**Q80. A cleaning job deletes blocks that no object refers to. How can it destroy living data, and how do you prevent this?**

<details><summary>Answer</summary>

An upload writes the bytes first and the row afterwards. If the job looks between these two steps, the bytes look like garbage. The upload then finishes, the user gets a confirmation, and the job deletes the bytes, in all copies. Shared blocks with a counter have the same race between "the block exists" and "add one to the counter".

I use three rules. Only bytes that have had no row for longer than any upload can last may go, for example seven days. The job marks first, makes the block unreadable, waits, checks again and then deletes, so a mistake becomes visible while it can still be undone. And the job has a limit: if it wants to delete much more than on a normal day, it stops and asks a person.

Lesson: [Object storage](02-case-studies/22_object_storage.md)
</details>

**Q81. Your Snowflake library has run for two years without trouble. Today the insert log shows 40 duplicate-key errors within one second. Lead the investigation.**

<details><summary>Answer</summary>

First the damage: the primary key refused the second row, so no data was overwritten, but 40 users got an error. Retrying with a *new* ID repairs these requests, and I check that the client does exactly that.

Then I decode the duplicate IDs. Each contains the time, the worker number and the sequence, so the evidence is in the IDs themselves:

- **All from one worker number, and two machines report it:** the number was given out twice. I look for a copied configuration, a second cluster, or a process that was frozen and woke up after its lease had ended. Stop one of them now; later check the lease before each ID.
- **One worker number and one machine, and the time in the IDs lies before the process start:** a restart while the clock was corrected backwards. Store the last used time.
- **One machine without a restart:** the clock jumped back and the library ignored it. The metric "clock offset" of the machine shows the jump.

Afterwards: an alarm on duplicate-key errors, a start that refuses a number in use, and a test with a fake clock that goes back.

Lessons: [Unique IDs and clocks](01-fundamentals/19_unique_ids_and_clocks.md), [Consistency and consensus](01-fundamentals/08_consistency_cap_and_consensus.md)
</details>

**Q82. What does "static stability" mean, and how would you check a failover plan for it?**

<details><summary>Answer</summary>

A system is statically stable if it continues to work when a dependency fails, without starting or changing anything. Example: I need 6 servers and run 9 in three zones. If a zone fails, 6 are left. Nobody has to start one.

To check a plan, I go through each step and ask: does it only use things that are already running (the data plane), or does it need a system that makes changes (the control plane)? Starting servers, creating a database, editing DNS records, a deployment: all of these may be overloaded or broken in a large outage. I replace them by prepared things: running capacity, records for both regions with health checks, configuration that is already there. I also ask where the tools themselves run: sign-in, secrets, the script. Then I test it by cutting off a region in a drill.

Lessons: [Systems in several regions](01-fundamentals/20_multi_region_systems.md), [Resilience patterns](01-fundamentals/12_resilience_patterns.md)
</details>

---

## Low-level design

Classes, rules and threads inside one program, from the [low-level design lessons](README.md).

**Q83. You get three sentences: "A library lends books. A member may have five books for three weeks. Late books cost a fee." Which class is hidden in this text, and why does it matter?**

<details><summary>Answer</summary>

The **loan**. The text names book and member, but the date, the deadline and the fee belong to neither of them. A book existed before the loan, and a member has up to five loans at once. So the loan gets its own class with the copy, the member, the start and the end. There is a second hidden class: the **copy**. The library may own three copies of one title, and a member borrows a copy and not a title. Whoever misses this stores `borrowed_by` in the book and can't lend the second copy. My rule: look for the event or the relationship with a beginning and an end. In a parking lot it's the ticket, in a cinema the booking.

Lesson: [Method and class diagrams](04-low-level-design/01_method_and_class_diagrams.ipynb)
</details>

**Q84. In a high-level design you say "the service checks the rule". In a low-level design you must say where. How do you find the place?**

<details><summary>Answer</summary>

I ask which object has all the data for the decision, and I take the smallest one that has it. "Does this parcel fit?" needs one compartment, so the compartment decides. "Which compartment is the best?" needs all of them, so the station decides. Then I check that no second path around the rule exists: if the compartment refuses a second parcel itself, no new method of the station can break the rule by mistake. In a system with several servers the same question has another answer: then the rule must also hold in the database, for example as a unique constraint, because two processes don't share objects.

Lessons: [Method and class diagrams](04-low-level-design/01_method_and_class_diagrams.ipynb), [Databases in system design](01-fundamentals/06_databases_in_system_design.md)
</details>

**Q85. Somebody shows you a class diagram with 25 classes for a 45-minute task. What do you ask?**

<details><summary>Answer</summary>

Three questions. First: which use case runs today? If none does, the diagram is a plan for a plan. Second: which of these classes have neither data that changes nor a rule of their own? They can become a field, an enum value or a dictionary entry. Third: which two subclasses differ only in a value? They are one class with a parameter. Usually five to eight classes stay. I'd also say what is good: names that the customer would understand, and lines that run in one direction only.

Lesson: [Method and class diagrams](04-low-level-design/01_method_and_class_diagrams.ipynb)
</details>

**Q86. Your colleague wants to hide a payment provider behind an interface "so that we can change it later". Is that a good use of a pattern?**

<details><summary>Answer</summary>

Yes, but for a better reason than the one given. Most teams change their provider rarely, and then the new one behaves differently anyway. The interface pays off on the first day, because tests can use a fake that declines a card, answers slowly or fails. So I make the interface as small as our own need, for example `charge` and `refund`, and not a copy of the provider's 40 methods. The class behind it is an **adapter**. Logging, retry and a time limit can be **decorators** with the same interface. What no pattern solves: a retry may charge twice, so the call needs an idempotency key.

Lessons: [Patterns in interviews](04-low-level-design/02_patterns_in_interviews.ipynb), [Payment system](02-case-studies/11_payment_system.md)
</details>

**Q87. An observer inside one program and a message queue between services look alike. When do you go from one to the other?**

<details><summary>Answer</summary>

Both separate the source from the receivers. The observer is a list of functions: the calls are fast, happen in the same process, and are lost if the program stops. That's fine for a screen or a counter. I go to a queue if one of three things is true: a receiver runs in another service, an event must survive a crash, or a slow receiver must not block the source. The price is another system to run, delivery at least once, so receivers must tolerate duplicates, and a delay. A step in between is a queue in memory with a worker thread: no blocking, but still no safety against a crash.

Lessons: [Patterns in interviews](04-low-level-design/02_patterns_in_interviews.ipynb), [Message queues and streaming](01-fundamentals/09_message_queues_and_streaming.md)
</details>

**Q88. An order has the fields `is_paid`, `is_packed`, `is_sent` and `is_cancelled`, and support reports "impossible" orders. What do you change in the code, and what in the database?**

<details><summary>Answer</summary>

In the code: one field `status` with an enum and a table of allowed steps, and a single method that changes it. Then a cancelled order can't be sent by accident. In the database: one column instead of four, and the step as a conditional update, `UPDATE orders SET status = 'sent' WHERE id = 7 AND status = 'packed'`. If it changes zero rows, somebody else was faster or the step isn't allowed. Without this condition, two servers could each read "packed" and go different ways. Before the migration I count the existing combinations of the four flags and decide for each strange one what it should become.

Lessons: [Patterns in interviews](04-low-level-design/02_patterns_in_interviews.ipynb), [Databases in system design](01-fundamentals/06_databases_in_system_design.md)
</details>

**Q89. Design a parking lot: where does the high-level design begin and the low-level design end?**

<details><summary>Answer</summary>

One building with two gates is a low-level problem: classes for spots, tickets and prices, one lock, and a small database so that a restart loses nothing. I'd say so, and ask whether that's what is meant. It becomes a high-level problem when the question changes: 2,000 parking lots of one company, an app that shows free places, payments, reservations. Then the decision "is this spot free?" stays in the lot, because the gate must also work without a network. The centre receives events ("car entered", "car left") through a queue and shows numbers that may be a few seconds old. A reservation is the only thing that needs an answer from the lot itself.

Lessons: [Parking lot](04-low-level-design/03_parking_lot.ipynb), [Message queues and streaming](01-fundamentals/09_message_queues_and_streaming.md)
</details>

**Q90. Two threads each run `if spot.is_free: spot.take()`. Show me how you prove that this is broken, and how you prove that your repair works.**

<details><summary>Answer</summary>

I don't start a thousand threads and hope. I make the gap certain: a barrier between the check and the change, so that both threads have checked before one of them takes the spot. With the old code the test fails in every run. The repair puts the check and the change under one lock. The same test must now pass, so the wait at the barrier needs a time limit: the second thread can't reach it while the first one holds the lock. In a database I do the same in one statement, `UPDATE … WHERE vehicle IS NULL`, and look at the number of changed rows.

Lessons: [Parking lot](04-low-level-design/03_parking_lot.ipynb), [Consistency, CAP and consensus](01-fundamentals/08_consistency_cap_and_consensus.md)
</details>

**Q91. In Python you need a check so that a ticket can't be used twice. In Rust you don't. Why?**

<details><summary>Answer</summary>

In Rust, `leave(ticket: Ticket)` takes the ticket by value. The value is moved into the method, and the caller no longer has it, so a second call doesn't compile. Two conditions belong to it: `Ticket` has no `Clone`, and its fields are private, so nobody can build one by hand. The type is a proof that somebody entered. It doesn't replace every check: a ticket from another parking lot has the right type too. And as soon as the ticket is printed on paper or sent as JSON, it's only data again, and the server must check it at run time.

Lesson: [Parking lot](04-low-level-design/03_parking_lot.ipynb), section "In Rust"
</details>

**Q92. "The elevators are too slow," says the owner of an office building. You may look at the control software. What do you do first?**

<details><summary>Answer</summary>

I ask what "slow" means: the wait in front of the door, or the whole trip? And when: in the morning, at lunch, always? Then I measure before I change anything: log each button press and each opening for a week, and look at the mean, the 95th percentile and the longest wait for each hour. If only the morning is bad, a better choice of the car or free cars that wait at the entrance may be enough. In the lesson's simulation, a dispatcher that estimates the time did with three cars what taking turns needed four for. If the cars are full all the time, software for choosing a car doesn't help much, and express zones or a choice of the floor in the lobby increase the capacity.

Lessons: [Elevator](04-low-level-design/04_elevator.ipynb), [Observability](01-fundamentals/13_observability.md)
</details>

**Q93. "Send the request to the closest one" fails for elevators. Does the same mistake exist in server systems?**

<details><summary>Answer</summary>

Yes, whenever distance stands for time and the load is ignored. A load balancer that always prefers the nearest data centre overloads it while others are idle. A cache or a shard that looks cheapest attracts all requests. The repair is the same: estimate when the work will be *finished*, so add the queue to the distance. Least outstanding requests is such an estimate. There's a second trap: if many dispatchers decide with the same old numbers, they all choose the same server. Choosing the better one of two random servers avoids that.

Lessons: [Elevator](04-low-level-design/04_elevator.ipynb), [Load balancing and proxies](01-fundamentals/03_load_balancing_and_proxies.md)
</details>

**Q94. How do you test software that controls a machine and depends on time?**

<details><summary>Answer</summary>

I take the clock out of the logic. The machine has a method `step` that does one thing, and a loop outside calls it: with a real timer in production, as fast as possible in a test. Then a whole morning takes less than a second. The tests come in three kinds: single situations ("a button is pressed during the ride"), random runs that check rules in every step ("never moves with open doors", "everybody arrives"), and measurements that compare two strategies with the same random input. The real sensors and motors hide behind small interfaces, and they need their own tests with the real device.

Lessons: [Elevator](04-low-level-design/04_elevator.ipynb), [Method and class diagrams](04-low-level-design/01_method_and_class_diagrams.ipynb)
</details>

**Q95. A bill of 100.00 is split by percent: 33.3, 33.3 and 33.4. How do you store the percentages and the parts?**

<details><summary>Answer</summary>

Not as `float`. I ask how many decimals the screen allows, and store whole numbers of that unit: 333, 333 and 334 per mille, with the rule that they add up to 1,000. The amount is in cents: 10,000. Each part is `cents * weight // 1000`, rounded down, and the remainders tell me who gets the missing cents. Here nothing is missing: 3,330 + 3,330 + 3,340. I store the calculated parts with the bill, because they are what the people agreed on. The percentages are only additional information for the edit screen. If a user enters 33 three times, I refuse and show "1 percent is missing". The program should never guess who pays it.

Lesson: [Expense sharing: Splitwise](04-low-level-design/05_expense_sharing_splitwise.ipynb)
</details>

**Q96. How do you test a program whose results are money, without writing down hundreds of expected numbers?**

<details><summary>Answer</summary>

With properties that hold for every input. For a division: the parts add up to the bill, and each part is less than one cent away from the exact value. For a group: all balances together are 0. For a suggestion: after the payments everybody is at 0, and there are at most n − 1 of them. Then I let a random generator with a fixed seed produce thousands of bills and check the properties after each step. In addition I calculate one result in two ways, for example the net balance directly and as the sum of the debts between pairs. A few tests with written numbers remain for the cases that people ask about: one cent for three people, a person with share 0, a bill of 0.

Lessons: [Expense sharing: Splitwise](04-low-level-design/05_expense_sharing_splitwise.ipynb), [Testing and quality](../02-core-cs/04-software-engineering/08_testing_and_quality.md)
</details>

**Q97. Your class works for one group of friends. What changes for an app with 50 million users?**

<details><summary>Answer</summary>

Surprisingly little in the core. A group is small, and groups have nothing to do with each other, so the group is the natural unit: all entries of one group are on one database node, and a new bill is one local transaction. The classes for entries, splits and suggestions stay. New are the things around them: an API with an idempotency key, so that a repeated request doesn't create a second bill; a list of all my groups with my balance in each, which I keep as a copy and update through events; notifications through a queue; and offline use, where phones create entries with their own IDs and send them later. Because entries are only added and never changed, late entries cause no conflict. They only change the balance.

Lessons: [Expense sharing: Splitwise](04-low-level-design/05_expense_sharing_splitwise.ipynb), [Partitioning](01-fundamentals/07_replication_partitioning_consistent_hashing.md), [API design](01-fundamentals/10_api_design.md)
</details>

**Q98. A program with threads hangs in production, about once a week. How do you find out whether it's a deadlock?**

<details><summary>Answer</summary>

First I look at what the threads are doing, before anybody restarts the program. In Python, `faulthandler.dump_traceback_later` or a signal registered with `faulthandler.register` prints the stack of every thread; other languages have thread dumps too. A deadlock looks like this: two or more threads stand at a line that takes a lock, the processor is idle, and the picture is the same ten seconds later. Then I write down for each thread which locks it has and which one it wants, and look for the circle. The repair is an order for the locks, or one lock instead of two. As a safety net I use a time limit when taking the lock and write a log entry with the name of the lock. That doesn't remove the mistake, but it turns a silent stop into an error message.

Lessons: [Ticket booking with threads](04-low-level-design/06_ticket_booking_with_threads.ipynb), [Deadlocks](../02-core-cs/02-operating-systems/06_deadlocks.md)
</details>

**Q99. In a booking system, when is a hold with a deadline better than a lock, and when is a lock better than a hold?**

<details><summary>Answer</summary>

A lock is for microseconds and lives in the memory of one process. Others wait for it without being told why, and if the owner dies, the lock must go with them. A hold is for minutes. It's a row in the data: everybody can see it, nobody waits at it, it survives a restart, and it ends by itself. So a person who thinks, or a bank that answers slowly, gets a hold. The short step that creates the hold gets a lock, or a conditional `UPDATE`. I need both: without the lock two customers could create a hold for the same seat, and without the hold I'd have to keep the lock during the payment.

Lessons: [Ticket booking with threads](04-low-level-design/06_ticket_booking_with_threads.ipynb), [Ticketmaster](03-assignments/DP-05_ticket_booking_ticketmaster.md)
</details>

**Q100. Your colleague says: "I added locks to every method of the class, so now it's thread-safe." What do you check?**

<details><summary>Answer</summary>

Four things. Do callers combine several calls? `if show.is_free(seat): show.hold(seat)` is a race even if both methods are locked, so the class needs one method for the whole step. Do methods hand out inner objects? If `free()` returns the real list instead of a copy, others change it without the lock. Is something slow or unknown inside the lock, such as a payment or a listener? Then the class is correct but everybody waits, or there's a deadlock. And is there a second lock somewhere, and in which order are they taken? "Thread-safe" is a statement about the rules that stay true, not about the number of locks. So I'd ask for the list of rules and for a test that makes the most dangerous gap certain with a barrier.

Lesson: [Ticket booking with threads](04-low-level-design/06_ticket_booking_with_threads.ipynb)
</details>

**Q101. You design a board game, and next month the company wants five more of them. What do you share between the games?**

<details><summary>Answer</summary>

Less than most people think. The layers are the same: a position (data), rules (functions from a position to allowed moves), a history of changes, and players who name a move. So the history with undo, the clock, the computer player with its search, and the network part can be shared, if they only use four operations: legal moves, do, undo, and "is it over, and who has won?". That is the interface. I don't share a class `Piece` with a method `move`, because noughts and crosses has no moving pieces, and cards have no board. I'd build the second game first, without a framework, and then take out what is really the same in both.

Lessons: [Chess](04-low-level-design/07_chess.ipynb), [Patterns in interviews](04-low-level-design/02_patterns_in_interviews.ipynb)
</details>

**Q102. All your tests are green. How do you find out whether they would notice a mistake?**

<details><summary>Answer</summary>

I put mistakes in and look whether a test becomes red. In the chess lesson, the famous counts 20, 400 and 8,902 stay exactly the same when castling, en passant and promotion are missing, because none of them can occur in the first three moves. So these tests say nothing about three rules. After switching off one rule at a time, I know which positions I need. Tools can do this automatically: they change a `<` into `<=` or remove a line, and report the changes that no test has noticed. It's called mutation testing. The coverage of lines is a weaker measure, because a line can be executed without any check of its result.

Lessons: [Chess](04-low-level-design/07_chess.ipynb), [Testing and quality](../02-core-cs/04-software-engineering/08_testing_and_quality.md)
</details>

**Q103. Undo with reversible changes, or with a copy of the state before each step? How do you decide?**

<details><summary>Answer</summary>

Three questions. How large is the state? A chess position has 32 entries, and a copy is as fast as calculating a change and taking it back. A document with a million words isn't copied for every key. Do I need the list of what was done? For a score sheet, a log or a "redo" button, changes are useful anyway. And what reaches the world outside? A sent e-mail can't be restored from a copy; it needs a compensating action. Copies are simpler, and with immutable objects nearly impossible to get wrong. If I use changes, I store before *and* after of everything that was touched, and I test that a long random sequence followed by the same number of undos ends exactly at the start.

Lessons: [Chess](04-low-level-design/07_chess.ipynb), [Patterns in interviews](04-low-level-design/02_patterns_in_interviews.ipynb), section 6
</details>

**Q104. You write a library that other teams use. What may it log, and what must it leave to the application?**

<details><summary>Answer</summary>

The library creates records: it takes a logger with its own name, and writes messages with a fitting level. Everything else belongs to the application: which levels are wanted, where the lines go, and how they look. So a library adds no handlers that write somewhere, and doesn't change the level of the root logger. In Python it adds at most a `NullHandler`, which does nothing. Otherwise an application with five libraries gets five formats and every line twice. I'd also avoid an error line for something that I report with an exception anyway, because the caller decides whether it's an error. This is the same separation as in the lesson: logger on one side, handlers and formatters on the other.

Lesson: [Thread-safe cache and logger](04-low-level-design/08_thread_safe_cache_and_logger.ipynb)
</details>

**Q105. A service with a cache, a log queue and an event bus slowly uses more and more memory. Where do you look?**

<details><summary>Answer</summary>

At everything that grows without a limit. The cache: is the limit a number of entries, while single entries can be huge? Then I limit the bytes. Entries that have expired also stay until somebody asks for them or space is needed, so a large limit means much dead memory. The queues: is there a maximum? A slow disk or a slow listener lets a queue without a limit grow until the process dies. So I show the length of each queue as a metric and give it a limit. The listeners: does everybody who subscribes also leave? A forgotten listener keeps its object, its thread and its queue alive. And small dictionaries on the side, such as "last time I logged this text", need a limit too.

Lessons: [Thread-safe cache and logger](04-low-level-design/08_thread_safe_cache_and_logger.ipynb), [Observability](01-fundamentals/13_observability.md)
</details>

**Q106. "Load once per key" works in one process. You have 20 servers behind a load balancer. What changes?**

<details><summary>Answer</summary>

With the class from the lesson, a popular key is loaded at most 20 times instead of thousands of times. Often that's good enough, and I'd say so first. If not, there are three steps. A shared cache in front of the source, so that usually only the first server loads. A short lock in the shared cache ("server 7 is loading until 12:00:05"), and the others show the old value or wait briefly; the lock needs a deadline, because its owner can die. Or the load balancer sends the same key always to the same server, by consistent hashing; then the simple class is enough again, but a popular key hits one server. In all cases expiry times get a small random part, so that many keys don't expire in the same second.

Lessons: [Thread-safe cache and logger](04-low-level-design/08_thread_safe_cache_and_logger.ipynb), [Caching](01-fundamentals/04_caching.md)
</details>

---

## What is overloaded, and what helps?

Many questions above are the same question in different clothes. This tree gives the first move, not the complete answer:

```mermaid
flowchart TD
    A["Something is too slow<br/>or too full"] --> B{"Where does the<br/>time go?"}
    B -->|"distance"| C["Fewer round trips,<br/>CDN, data closer"]
    B -->|"waiting for<br/>another service"| D["Timeout, limited calls,<br/>fallback, or do it later"]
    B -->|"app servers"| E["More copies<br/>of stateless servers"]
    B -->|"database"| F{"Reads or<br/>writes?"}
    F -->|"reads"| G["Index, then cache,<br/>then replicas"]
    F -->|"writes"| H{"Only a<br/>short peak?"}
    H -->|"yes"| I["Queue and<br/>batched writes"]
    H -->|"no"| J["Write less, split table<br/>groups, shard last"]
```

*Reading the diagram:* begin at the top and measure before you follow an arrow. The left side is about waiting, the right side about work.

---

## Trade-off flashcards

Cover the two middle columns. Say for each row when you take which side, and what it costs.

| Decision | Take the first when … | Take the second when … | Lesson |
|---|---|---|---|
| **Scale up or out** | a relational database still fits on a larger machine | servers are stateless, or one failure must not stop you | [02](01-fundamentals/02_scalability_availability_reliability.md) |
| **Layer 7 or layer 4 balancer** | HTTP and gRPC: decide per request | other protocols, TLS that must stay closed, extreme rates | [03](01-fundamentals/03_load_balancing_and_proxies.md) |
| **Cache-aside or write-through** | default: only requested data is cached | data is read right after each write, and slower writes are fine | [04](01-fundamentals/04_caching.md) |
| **Pull or push CDN** | many small files, unknown demand | large files, predictable demand | [05](01-fundamentals/05_cdn_and_edge.md) |
| **SQL or key–value** | transactions, joins, questions you don't know yet | one known key, more load than one node can take | [06](01-fundamentals/06_databases_in_system_design.md) |
| **Normalise or denormalise** | exactness counts: balances, permissions | reads far outnumber writes × copies, and somebody repairs the copy | [06](01-fundamentals/06_databases_in_system_design.md) |
| **Read replicas or sharding** | reads are the problem | writes or size exceed one node, and all cheaper steps are done | [06](01-fundamentals/06_databases_in_system_design.md) |
| **Hash or range partitioning** | even load, access by exact key | "from … to …" queries, and new data doesn't hit one place | [07](01-fundamentals/07_replication_partitioning_consistent_hashing.md) |
| **Local or global index** | writes must stay simple and fresh | reads by that value are frequent and must not ask all partitions | [07](01-fundamentals/07_replication_partitioning_consistent_hashing.md) |
| **Synchronous or asynchronous replication** | no confirmed write may be lost, copies are close | copies are far away, losing some seconds is bearable | [02](01-fundamentals/02_scalability_availability_reliability.md), [07](01-fundamentals/07_replication_partitioning_consistent_hashing.md) |
| **Strong or eventual consistency** | a wrong answer does harm: last seat, unique name | a late answer is fine: counters, feeds | [08](01-fundamentals/08_consistency_cap_and_consensus.md) |
| **2PC or saga** | partitions inside one database product | several services or companies | [08](01-fundamentals/08_consistency_cap_and_consensus.md) |
| **Synchronous call or message** | the caller needs the answer now | others only need to know, and may be down | [09](01-fundamentals/09_message_queues_and_streaming.md), [18](01-fundamentals/18_microservices_and_architecture_patterns.md) |
| **Task queue or log** | one worker per job, own retries | several readers, order per key, replay | [09](01-fundamentals/09_message_queues_and_streaming.md) |
| **Cursor or offset pages** | large, changing or public lists | small admin lists with page numbers | [10](01-fundamentals/10_api_design.md) |
| **REST or gRPC** | strangers use the API | both sides are your own services | [10](01-fundamentals/10_api_design.md) |
| **Token bucket or fixed window** | protecting an API, bursts allowed | daily or monthly quotas | [11](01-fundamentals/11_rate_limiting.md) |
| **Fail open or fail closed** | the check is a convenience: normal rate limits | the check protects: permissions, login attempts | [11](01-fundamentals/11_rate_limiting.md), [14](01-fundamentals/14_security_fundamentals.md) |
| **Session or JWT** | one web application, logout must work at once | many services or other companies check the login | [14](01-fundamentals/14_security_fundamentals.md) |
| **Row or column store** | single records, many small writes | sums over millions of rows, few columns | [15](01-fundamentals/15_storage_and_data_platforms.md) |
| **Batch or stream** | somebody reads the result tomorrow | an action follows within seconds or minutes | [16](01-fundamentals/16_batch_and_stream_processing.md) |
| **Database search or search engine** | up to a few million documents, simple ranking | facets, synonyms, ranking, many searches | [17](01-fundamentals/17_search_systems.md) |
| **Monolith or services** | one team, unclear borders: a *modular* monolith | teams block each other, or a part must scale differently | [18](01-fundamentals/18_microservices_and_architecture_patterns.md) |
| **Push or pull feed** | ordinary accounts: fill the lists on writing | stars with millions of followers: merge on reading | [Case 04](02-case-studies/04_news_feed.md) |

---

## Numbers to know by heart

These are orders of magnitude, not benchmarks. [Lesson 01](01-fundamentals/01_estimation_and_latency_numbers.md) explains where they come from and how to use them.

| Quantity | Value | Good for |
|---|---|---|
| 1 day | 86,400 s ≈ 10⁵ s | 1 million per day ≈ 10 per second |
| Peak | 3 × average, unless the text argues otherwise | sizing servers |
| Read from memory | ~100 ns | why caches work |
| Random read from an SSD | ~100 µs | 1,000 × slower than memory |
| Round trip inside a data centre | ~0.5 ms | counting calls per page |
| Seek on a spinning disk | ~10 ms | about 100 random reads per second |
| Round trip between continents | ~150 ms | CDN, regions, consistency |
| One Redis node | ~100,000 simple operations/s | caches, counters, sessions |
| One relational node, writes | a few thousand/s | the usual first bottleneck |
| One relational node, simple indexed reads | about 10,000/s | is a cache needed? |
| One app server, ordinary logic | about 1,000 requests/s | plan for 60 %, so 600 |

---

## Phrases that help and phrases that hurt

| Instead of … | say … | Because |
|---|---|---|
| "We use Kafka." | "I need a durable log that several readers use at their own speed, for example Kafka." | a property is a reason, a product name isn't |
| "It must be fast." | "p99 under 300 ms, measured at our servers." | only a number can be checked |
| "We'll just scale horizontally." | "App servers: more copies. The database: that doesn't work so easily, because …" | the difficult part is what they want to hear |
| "NoSQL is faster." | "All reads use one key, and 50,000 writes per second exceed one node." | the access pattern decides |
| "That can't happen." | "If it happens, the user sees … and we notice it by …" | failures are part of the design |
| "Exactly-once delivery." | "At least once, and the consumer ignores repetitions by event ID." | the first one can't be promised over a network |
| "That's best practice." | "I choose A over B because of X. I would switch if Y." | judgement is what is graded |
| *(ten minutes of monologue)* | "Shall I go deeper here, or finish the overview first?" | interviewers can only help if you stop |
| "I know this system, I'll draw it." | "Before I draw: how fresh must the data be?" | a memorised design breaks at the first change |
| *(a bluff)* | "I haven't operated this. I know this property of it, and I would test …" | one more question exposes a bluff |

---

## Mock interview plan

Do one mock per week, or every third day if an interview is near. **Rules:** speak aloud, draw by hand or in a simple tool, stop when the time is over. A partner plays the interviewer and brings in the interruption after about half of the time. Without a partner, record yourself. Look at the solution only after you have scored yourself.

| Mock | Problem | Time | Concentrate on | Interruption | Compare with |
|---|---|---|---|---|---|
| 1 | [DP-01 Pastebin](03-assignments/DP-01_pastebin.md) | 45 min | all seven steps in time, a complete diagram by minute 25 | "One paste gets 5 million views in an hour." | [URL shortener](02-case-studies/01_url_shortener.md) |
| 2 | [DP-06 Leaderboard](03-assignments/DP-06_game_leaderboard.md) | 50 min | estimates that decide something; not sharding too early | "The node with the weekly board has just died." | [Key–value store](02-case-studies/03_distributed_key_value_store_and_cache.md) |
| 3 | [DP-02 Photo sharing](03-assignments/DP-02_photo_sharing_instagram.md) | 60 min | the read path: sizes, CDN, hot keys, counters | "A deleted photo is still visible in Brazil." | [News feed](02-case-studies/04_news_feed.md), [Video streaming](02-case-studies/07_video_streaming_platform.md) |
| 4 | [DP-05 Ticket booking](03-assignments/DP-05_ticket_booking_ticketmaster.md) | 60 min | exactness, timeouts, idempotency, a waiting room | "The payment succeeded after the hold had ended." | [Payment system](02-case-studies/11_payment_system.md) |
| 5 | [DP-08 Food delivery](03-assignments/DP-08_food_delivery.md) | 60 min | states, who may change them, time limits, events | "A third of the couriers go offline at dinner time." | [Notification system](02-case-studies/06_notification_system.md), [Ride sharing](02-case-studies/10_ride_sharing_and_geospatial.md) |
| 6 | [DP-07 Metrics and logging](03-assignments/DP-07_metrics_and_logging_system.md) | 60 min | senior level: lead the talk, cost, operation, what you leave out | "Cut the cost in half. What goes?" | [Job scheduler](02-case-studies/12_distributed_job_scheduler.md) |

**More material:** [DP-03 File sync](03-assignments/DP-03_file_sync_dropbox.md) and [DP-04 Collaborative editor](03-assignments/DP-04_collaborative_editor_google_docs.md) are the hardest problems; do them after mock 4, together with the [chat case study](02-case-studies/05_chat_and_messaging.md). Good extras after mock 2: [rate limiter](02-case-studies/02_rate_limiter_service.md), [autocomplete](02-case-studies/08_search_autocomplete.md), [web crawler](02-case-studies/09_web_crawler.md). For machine-learning roles, replace mock 6 by [recommendations](02-case-studies/13_ml_system_recommendations.md) or the [LLM platform](02-case-studies/14_llm_application_platform.md).

**Scoring sheet.** Give 0 to 3 points per row: 0 = missing, 2 = between the two columns. The scale is only for your own practice; companies use their own.

| Area | 1 point | 3 points |
|---|---|---|
| **Requirements** | functions listed, qualities without numbers | 3–4 targets with numbers, scope agreed, the special difficulty named |
| **Estimates** | correct arithmetic | each number leads to a decision, and one of them lets you leave something out |
| **Design** | boxes without a story | one write and one read path work from end to end; every box has a requirement |
| **Depth** | knows the names of the parts | explains how two parts work, where they break, and with which numbers |
| **Trade-offs** | one alternative mentioned | decision, reason, price, and the signal for switching |
| **Communication** | needs to be led | announces steps, checks in, uses hints, finishes with a summary |

Of 18 points, **14 or more with nothing below 2** is a good result. After each mock, write down your weakest row, read the lesson for it, and solve one exercise from there. Repeat the same problem after a week, from an empty page.
