# SD-09 · Delivering hospital lab results to six systems

**Lesson:** [09 — Message queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md) · ~60 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A hospital group has one central laboratory system. It finishes about **600,000 results per day** (a blood count, a potassium value, a culture). Between 06:00 and 06:10 the morning analysers deliver **30,000 results in ten minutes**. A result is about 5 KB. Today the lab system calls every receiving system directly, one after the other; when one of them is down, the lab's screens freeze.

Six systems need the results:

| Receiver | Needs | Behaviour |
|---|---|---|
| Electronic patient record | every result | fast, about 100 ms per write |
| Ward alerts | only critical results (about 1 %) | a nurse must see them within **30 seconds** |
| Family-doctor gateway | results of outpatients (about 40 %) | accepts at most **20 results/s**; switched off for up to **48 hours** on some weekends |
| Patient app | released results | a duplicate push message is annoying, a missing one is worse |
| Billing | every result, once per month in total | must not charge a test twice |
| Research warehouse | every result, without names | may be a day late; sometimes wants the last 30 days again |

Extra facts: about 0.5 % of the results are **corrected** later under the same result number. An old value must never overwrite a corrected one. No result may be lost.

**Deliver:**
- which steps stay synchronous and which become asynchronous;
- the kind of broker (task queue, pub/sub, log) and why; topics, keys and partitions, with an estimate;
- the delivery guarantee per receiver, and how each one deals with duplicates and with corrections that arrive out of order;
- how a result gets from the lab database to the broker without being lost;
- the failure plan: a receiver is down for 48 hours, one result crashes its consumer, the broker is unreachable;
- what you monitor, and who is woken up by what.

**Rubric — a strong answer:**

- [ ] Estimates the average, peak and burst rate, the storage for the chosen retention, and the backlog after 48 hours, with units.
- [ ] Chooses a replayable log (or a queue per receiver behind a topic) and gives a reason tied to the requirements, not to a product name.
- [ ] Gives every receiver its own consumer group or queue, so that a slow one cannot delay the others.
- [ ] Picks a key that keeps all versions of one result in order, and can say what this choice does *not* order.
- [ ] Never claims "exactly once" for the push message or the bill; shows an idempotent consumer with a key and a uniqueness constraint.
- [ ] Protects corrected values with a version comparison, not with arrival order.
- [ ] Closes the gap between the lab database and the broker with an outbox or change data capture.
- [ ] Separates transient from permanent errors, and gives the dead-letter queue an owner, an alarm and a replay procedure.
- [ ] Treats critical results as a separate path with its own time limit and an escalation when nobody confirms.

**Hints**

<details><summary>Hint 1</summary>

Write down, for each receiver, what happens when it gets a result twice, late, or in the wrong order. Six different answers mean six different consumers, but still only one stream of results.
</details>

<details><summary>Hint 2</summary>

The family-doctor gateway is off for 48 hours and then accepts 20 results per second. How many results are waiting, how long does it take to catch up while new ones arrive, and what does that say about the retention you need?
</details>

<details><summary>Hint 3</summary>

"Reached the ward system" and "a nurse has seen it" are different events. A broker can only promise the first one. What tells you that the second one did not happen?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Numbers.**
   - 600,000 per day ÷ 10⁵ s ≈ **6 results/s** on average, about 18/s at peak; the morning burst is 30,000 ÷ 600 s = **50/s**. For any broker this is a small load. The difficulty is correctness, not throughput.
   - 5 KB × 600,000 = 3 GB per day. 30 days for the research replay = 90 GB, or 270 GB with three replicas. Cheap.
2. **Boundary.** The lab system does one local transaction: store the result and an outbox row. Everything else is asynchronous, so no receiver can freeze the lab.
3. **Broker.** A partitioned log, because several systems need the same results at different speeds, one of them wants to read 30 days again, and a receiver may be away for two days. A topic with one durable queue per receiver also works; then the research replay has to come from the warehouse or the database.
4. **Topics and key.** `lab-results` with the key `result_id`: every version of one result lands in one partition, in order. (A key of `patient_id` also orders all results of one patient; choose it if a receiver needs that.) The patient record needs 50/s × 0.1 s = 5 parallel writers during the burst, so 12 partitions leave room. The message carries `event_id`, `result_id`, `version`, `status`, `released_at`.
5. **Lab database to broker.** Transactional outbox, read by a relay or by change data capture. If the broker is unreachable, rows wait in the outbox and the lab keeps working. The relay may publish a row twice, so the pipeline is at-least-once.
6. **Receivers.**
   - **Patient record:** upsert `WHERE version < new_version`. Duplicates and old versions change nothing.
   - **Ward alerts:** a small separate topic `critical-results` with its own consumers, so that the morning burst cannot delay it. Alarm if a message is older than 10 s. The nurse's confirmation is a message too; without one after a few minutes, escalate to the next person by telephone. This rule lives in the application, not in the broker.
   - **Family doctors:** its own consumer group, limited to 20/s. Off for 48 h: 240,000 per day × 2 = **480,000 waiting**. Catching up at 20 − 2.4 = 17.6/s takes about **7.6 hours**. Retention must be far above 48 h; 30 days is.
   - **Patient app:** store `event_id` in the same transaction as the "to send" row, pass it to the push provider as a deduplication key if the provider supports one, and accept a rare duplicate.
   - **Billing:** unique constraint on `(result_id, charge_type)`. A corrected value is not a second charge.
   - **Research:** reads in batches, removes names on the way in, replays by resetting its own offset.
7. **Errors.** Network errors and 5xx: retry with growing pauses. A result that cannot be parsed: after 3–5 attempts into the dead-letter topic of that receiver, with the error text, the original key and the consumer version. An open entry is a missing result for a patient, so it alerts a person within minutes and is replayed after the fix.
   - A correction can overtake its parked original; the version comparison makes the later replay harmless.
8. **Monitoring.** Age of the oldest unprocessed message per consumer group (with separate limits: 10 s for alerts, 5 min for the patient record, 3 days for the gateway), number of messages in each dead-letter topic, age of the oldest outbox row, and a daily reconciliation: count results per hour in the lab database and in each receiver, and list the differences.
9. **Privacy.** Encrypt in transit and at rest, limit who may read each topic, and keep names out of logs and dead-letter tooling. Health data in a replayable log must also follow the deletion rules.

Main trade-offs to mention:
- one topic with filtering in the consumers (simple, one truth) against a separate critical topic (isolation, one more thing to run);
- key `result_id` (even load) against `patient_id` (order across results);
- 30 days in the log (easy replay) against a short retention plus a warehouse (less sensitive data lying around).
</details>

**More practice:**

- [Apache Kafka documentation — design](https://kafka.apache.org/documentation/#design) — read the part on message delivery semantics and check your guarantees against it.
- [Pattern: Transactional outbox (microservices.io)](https://microservices.io/patterns/data/transactional-outbox.html) — the pattern of step 5, with its drawbacks.
- [Amazon SQS — using dead-letter queues](https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-dead-letter-queues.html) — how a managed queue parks and replays failed messages. Redesign the exercise with SQS and list what changes.
