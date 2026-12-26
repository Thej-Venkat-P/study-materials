# SD-08 · Gift cards in three regions

**Lesson:** [08 — Consistency, CAP and consensus](../01-fundamentals/08_consistency_cap_and_consensus.md) · ~50 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A retail group sells gift cards. Its shops and web shops run in three regions: **Virginia, Frankfurt and Singapore**. A round trip between any two regions takes about 150 ms, inside a region about 0.5 ms. There are 20 million active cards. Assume 1 day ≈ 10⁵ s and a peak of 3 × the average.

| Operation | Per day | Rule |
|---|---|---|
| Redeem: subtract an amount at a till | 2 million | the balance must **never** go below zero; the till waits at most 2 s |
| Show the balance in the app | 30 million | under 200 ms |
| Transfer an amount from one card to another | 50,000 | money must not appear or disappear |
| Promo counter "already 1,203,441 gifts given" on the home page | shown constantly | roughly right |
| Nightly job: lock cards that expired today | once | must not run twice in a way that locks or books anything double |

Once or twice a year, one region loses its connection to the others for about 20 minutes.

**Deliver:**
- a table: operation → consistency that it needs → why;
- where the data of one card lives, who may write it, and how many copies exist where;
- the latency of a redemption at home and in a foreign region;
- what happens in each region during the 20-minute cut, per operation;
- the transfer: how it works, and what happens if it stops half-way;
- the nightly job, including a machine that freezes in the middle;
- what you tell the business in two sentences.

**Rubric — a strong answer:**

- [ ] Decides **per operation**, not once for the system ("we are CP" is not an answer).
- [ ] Sees that "check the balance, then subtract" is one atomic step that needs a single decision-maker (a leader or consensus), not just R + W > N.
- [ ] Gives every card a **home region**, with its copies in different zones, and computes the latency for both cases.
- [ ] Says what is lost if a whole region burns down, and what it costs to avoid that.
- [ ] Describes the cut correctly: the other regions continue; only foreign cards in the cut-off region are affected.
- [ ] Offers a business alternative to "refuse" (a small offline limit) and computes the risk.
- [ ] Makes the transfer safe with a transaction (same partition), 2PC or a saga, and gives a reason.
- [ ] Protects the nightly job with a lease **and** a fencing token or idempotent updates.
- [ ] Uses cheap, weak consistency for the balance display and the counter.

**Hints**

<details><summary>Hint 1</summary>

Two tills in two regions redeem the last 50 euros of the same card in the same second. Who decides? What does that decision cost in milliseconds?
</details>

<details><summary>Hint 2</summary>

Most cards are used where they were bought. What if each card had one region that is allowed to decide about it?
</details>

<details><summary>Hint 3</summary>

During the cut, "refuse everything" and "allow everything" are both bad. What would a bank's payment terminal do with a payment of 15 euros when it is offline?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Rates.** Redeem 20/s, peak 60/s. Balance views 300/s, peak 900/s. Tiny: this problem is about correctness and distance, not about load.
2. **Consistency per operation.**
   - Redeem: linearizable per card, as a conditional write (`balance >= amount`).
   - Balance display: may be seconds old, but *read-your-writes* directly after a redemption.
   - Transfer: both changes or none.
   - Counter: eventual; each region counts, a job adds up.
   - Nightly job: at most one *effective* run.
3. **Placement.** Each card has a **home region** (where it was bought). Its partition has 3 copies in 3 zones there, with consensus (majority of 2). An asynchronous copy goes to a second region for disasters.
4. **Latency.** At home: 1–2 ms for the majority plus the application. In a foreign region: the request is forwarded, 150 ms. Both far below 2 s.
   - If all copies were spread over three regions, *every* redemption would wait 150 ms, but no region failure could lose data. With 60 per second and a limit of 2 s, that is a valid choice too! State the reason: home-region copies lose a few seconds of redemptions in a regional disaster (recovery point > 0), spread copies lose nothing.
5. **The 20-minute cut of Singapore.**
   - Virginia and Frankfurt: work normally, including each other's cards.
   - Singapore cards in Singapore: work normally with home-region copies.
   - Foreign cards in Singapore and Singapore cards elsewhere: the decision-maker can't be reached. Default: refuse. Alternative: allow up to 20 euros per card offline, store it locally, book it later. Risk: a third of the peak is 20 redemptions/s × 1,200 s = 24,000. If 1 % of these overdraw by the full 20 euros, it costs 4,800 euros.
   - Balance display: show the local copy with "as of 14:32".
   - With spread copies instead: the majority side (Virginia, Frankfurt) decides about all cards; Singapore can't redeem at all.
6. **Transfer.** Cards may live in different partitions and regions.
   - Saga: subtract from card A and write a "transfer pending" record in the same transaction; add to card B with the transfer id as idempotency key; mark as done. If B is locked or unknown, give the amount back to A. For seconds, the money is "in transit", and it's visible as such in the ledger.
   - 2PC would also work if one database product spans all partitions, but it holds locks across 150 ms and blocks when the coordinator is unreachable.
7. **Nightly job.** A lease from etcd or a similar service, with its increasing number. Each update carries the number, and the database rejects older ones. In addition, the update is idempotent: `SET status = 'expired' WHERE expires_on < :d AND status = 'active'`. With that, a double run does no harm at all. Then the lease only saves work.
8. **For the business.** "A card works everywhere, and nobody can spend money twice. Once or twice a year, for about 20 minutes, foreign cards in one region are limited to 20 euros."

Main trade-offs to mention:
- home region (fast, small loss in a disaster) vs three-region quorum (150 ms, no loss);
- refusing vs a bounded offline risk: a business decision with a price tag;
- saga (available, visible intermediate state) vs 2PC (hidden, but blocking).
</details>

**More practice:**

- [Jepsen — Consistency models](https://jepsen.io/consistency/models) — click through the map and find the model for each operation above.
- [Martin Kleppmann — How to do distributed locking](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) — the frozen machine in detail.
- [The Secret Lives of Data — Raft](https://thesecretlivesofdata.com/raft/) — replay the 20-minute cut as an animation.
