# SD-13 · Watching the login path of an online bank

**Lesson:** [13 — Observability](../01-fundamentals/13_observability.md) · **Lab:** [observability lab](../01-fundamentals/13_observability_lab.ipynb) · ~50 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** An online bank has **3 million customers** and about **2 million logins per day**. A login passes through these steps:
1. the web or app gateway;
2. the identity service, which checks the password against its own database;
3. a device-risk service run by a **partner company**;
4. a one-time code, sent by an **SMS provider** or as a push message;
5. the session store, which creates the session.

About **10 %** of all attempts use a wrong password. That is normal. Last month the SMS provider accepted every message but delivered none of them for 40 minutes. No server reported an error, and the bank learned about it from angry posts on social media. Design the observability of this path so that this can't happen again.

Targets:
- **Success:** 99.95 % of *valid* login attempts succeed, measured over 30 days.
- **Speed:** 99 % of logins need less than 1 second of server time (the time the customer needs to type the code doesn't count).
- **Detection:** a complete outage pages somebody within 2 minutes; a problem that would use up the monthly error budget in a few days pages within hours.
- **Privacy:** no telemetry system may contain a password, a one-time code, a session token or a full account number.

**Deliver:**
- a precise definition of the two SLIs: what counts as valid, as good, and where you measure;
- the error budget in failed logins and in minutes;
- which metrics, logs and traces each step produces, with the labels of the metrics;
- the alert rules with windows and thresholds, and who gets which alert;
- one dashboard, from top to bottom;
- what you never log, and how you enforce it;
- a short runbook for "Android customers can't log in since 08:10".

**Rubric — a strong answer:**

- [ ] Separates wrong passwords (valid behaviour, not an error) from failures of the bank, and still watches the *rate* of wrong passwords, because a jump means an attack or a broken client.
- [ ] Computes the budget: 60 million attempts in 30 days × 0.05 % = **30,000 failed logins**, or 21.6 minutes of complete outage.
- [ ] Finds the silent failure with an **end-to-end signal**: codes entered ÷ codes sent, per provider and channel, plus a synthetic login every minute.
- [ ] Uses labels with few values (channel, step, outcome, provider) and never a customer or device ID as a label.
- [ ] Alerts on burn rates with two windows, converts them to error rates for 99.95 %, and handles the quiet hours of the night.
- [ ] Reports latency as a histogram with a bucket edge at exactly 1 second, split by step.
- [ ] Propagates one trace ID through all steps, records the partner calls as spans, and keeps all failed traces.
- [ ] Protects the telemetry: allow-list of fields, masking at the source, short retention, separate audit log.
- [ ] Pages only on symptoms that customers feel, and sends the rest as tickets.

**Hints**

<details><summary>Hint 1</summary>

Write down five outcomes of a login attempt: success, wrong password, blocked by risk check, customer gave up, our failure. Which of them belong in the denominator of the success rate? Which one hides the SMS incident?
</details>

<details><summary>Hint 2</summary>

For an SLO of 99.95 % the error budget is 0.05 %. A burn rate of 14.4 is then an error rate of 14.4 × 0.05 % = 0.72 %. How many failed logins is that in one hour at 3 a.m., when only 2 logins per second arrive?
</details>

<details><summary>Hint 3</summary>

The bank can't see inside the SMS provider. But it can see how many customers type a code within two minutes after it was sent. What does that number normally look like, and what happens to it in the incident?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Load.** 2 M per day ÷ 10⁵ s = 20 logins/s on average, 60/s at peak (3 ×). Small numbers: money and storage are not the problem here, clarity is.
2. **SLIs, measured at the gateway.**
   - *Success:* good ÷ valid. Valid = all attempts minus wrong passwords, blocked customers and malformed requests. Good = session created, **or** code sent and *confirmed or still pending within 2 minutes*. An attempt whose code was never entered counts as "abandoned" and is tracked separately.
   - *Speed:* share of logins with less than 1 s of server time, summed over the steps.
3. **Budget.** 60 M × 0.05 % = 30,000 failed logins per 30 days (if nearly all attempts are valid), equal to 21.6 minutes of complete outage. The 40 silent minutes would have used almost two monthly budgets.
4. **Metrics.** `login_attempts_total{channel, step, outcome}`: 3 channels × 5 steps × 6 outcomes = 90 series per server, and a duration histogram per step. `otp_sent_total` and `otp_confirmed_total` with `{provider, channel}`. A customer ID as a label would create up to 3 million times as many series.
5. **The silent failure.** Alert when *codes confirmed ÷ codes sent* over 10 minutes falls below, for example, half of its usual value for that hour. Add a **synthetic login**: a robot customer logs in every minute through each provider with a real test phone number. Two failures in a row page somebody. Fall back to the second provider or to push messages.
6. **Alerts for 99.95 %.**
   - Page: error rate above **0.72 %** over 1 hour and 5 minutes (burn rate 14.4).
   - Page: above **0.3 %** over 6 hours and 30 minutes (burn rate 6).
   - Ticket: above 0.05 % over 3 days and 6 hours (burn rate 1).
   - A complete outage (100 % errors) reaches burn rate 14.4 over one hour after about 26 seconds, so the 2-minute target holds even with a scrape interval of 30 seconds.
   - At night 2 logins/s are 7,200 per hour; 0.72 % of that is 52 failures. Enough to be meaningful, so no special night rule is needed.
   - Partner slow, disk 80 % full, one node down: ticket or dashboard, not a page.
7. **Traces and logs.** The gateway creates the trace ID and passes it on in the `traceparent` header. Partner calls are client-side spans with provider name, duration and result code. Keep 100 % of failed and slow traces and 5 % of the rest. Logs: one structured line per step, about 1 KB, 5 lines per login: 10 GB per day, kept 30 days.
8. **Privacy.** A logging library with an **allow-list** of fields; everything else is dropped. The customer appears as a keyed hash (or an internal ID), so support can search for one person without exposing the account number. Automatic tests search the logs for known test passwords and codes. The **audit log** (who logged in, from where, when) is a separate, append-only store with its own retention and access rules ([lesson 14](../01-fundamentals/14_security_fundamentals.md)).
9. **Dashboard, top to bottom.** Budget left and burn rate → success rate, traffic, p50 and p99 for the whole path → the same per step → code confirmation rate per provider → partner latency and errors → database and servers (utilisation, saturation, errors) → markers for deployments.
10. **Runbook for Android at 08:10.** Success rate split by channel: only Android? Then by app version: a release this morning? Then by step: which step fails? Open a failed trace of that step, read the log lines with its trace ID. If a release is the cause: roll back first, investigate later. Post an update to the status page after 10 minutes.

Trade-offs to mention:
- counting "abandoned" logins as failures finds silent problems but adds noise; a separate alert is cleaner;
- synthetic logins find problems at night but cover only the paths you scripted;
- keeping full traces for failures costs little here (20 logins/s), and would not at 20,000/s.
</details>

**More practice:**

- [Google SRE workbook — Implementing SLOs](https://sre.google/workbook/implementing-slos/) — from user journeys to SLIs, targets and an error budget policy, with an example.
- [Google SRE workbook — Alerting on SLOs](https://sre.google/workbook/alerting-on-slos/) — the alert rules above, built up in six steps.
- [OWASP — Logging cheat sheet](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html) — which events to log, and which data must never appear in a log.
