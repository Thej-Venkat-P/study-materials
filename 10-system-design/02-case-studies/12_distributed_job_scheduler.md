# Distributed job scheduler — cron for a whole company, without lost or doubled runs

**10 · System design › Case studies · Lesson 12** · ~90 min · Level: Stretch · Prerequisites: [message queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md), [consistency, CAP and consensus](../01-fundamentals/08_consistency_cap_and_consensus.md), [transactions and concurrency](../../02-core-cs/01-databases/11_transactions_and_concurrency.md) · updated: 2026-12-26

## What you'll learn

- Design a service that starts 50 million jobs per day at the right moment.
- Find the jobs that are due **now** among 10 million schedules without reading them all.
- Let many workers compete for jobs so that each job is **claimed once**, with leases and heartbeats.
- Explain why a job can still run twice, and stop the damage with **fencing tokens** and run ids.
- Choose a policy for retries, overlapping runs, priorities and runs that were **missed** during an outage.
- Handle time zones and daylight saving, where 02:30 may not exist, or may happen twice.

## Big picture

> **Try it first.** Take 45 minutes: "Design cron for a company with thousands of teams." Then read on and compare.

On one Linux machine, **cron** starts programs at fixed times. A line such as `0 6 * * *` means "every day at 06:00". It works well, until that machine is switched off at 05:59. Nobody runs the job, and nobody notices.

Think of a railway. There is a **timetable** (what should leave, and when), a **dispatcher** (who takes which train), and **drivers** (who do the work). If a driver falls ill, another one takes over, but two drivers must never take the same train. And if a storm closes the line for three hours, somebody must decide: run all the trains that were missed, or only the next one?

| Question | Cron on one machine | Our service |
|---|---|---|
| The machine dies | jobs are lost silently | another machine takes over |
| Two machines for safety | every job runs twice | each run is claimed once |
| A job hangs | it hangs until somebody looks | a lease expires, a retry starts |
| 500,000 jobs at midnight | the machine collapses | spread, queued by priority |

What makes this system special: starting a job is easy, but knowing **whether somebody has already started it** is hard. That question is a small consensus problem, and it appears again for every single run.

## 1. Requirements

**Functional**

- Create, change, pause and delete a **schedule** (a cron expression with a time zone), or a **one-off job** ("run at 14:30 on Friday").
- Start each run at its time. The work itself is done by a worker program or behind an HTTP address that the team provides.
- Retry failed runs, stop runs that take too long, keep a history of 30 days.
- Per schedule: what to do about overlaps and missed runs.

**Non-functional** (assumed targets)

| Quality | Target |
|---|---|
| Punctuality | 99 % of runs start within 5 s of the planned time, except in announced midnight peaks |
| Reliability | **no run is lost**; a double start is rare, and can be recognised by the job |
| Availability | 99.95 % for starting jobs |
| Fairness | one team's 100,000 jobs must not block another team's single job |

**Out of scope:** the code of the jobs, building containers, and workflows with dependencies (Exercise 4).

**Questions to ask:** How punctual must it be: a second or a minute? How long do jobs run? Is a missed run worse than a double run? May we shift jobs by a few minutes to spread the load?

The third question decides most of the design, and there is no general answer. Sending a newsletter twice is worse than sending it late. Refreshing a cache twice harms nobody. Google's cron team writes that it [prefers skipping a launch to risking a double one](https://sre.google/sre-book/distributed-periodic-scheduling/) (SRE book, chapter 24), because an owner can repair a skipped run more easily. We decide differently: **at least once, with a run id that makes repeats harmless**, and let owners choose "at most once" per schedule.

## 2. Estimates

Assume 10 million active schedules and 50 million runs per day. One day ≈ 10⁵ s, and 1 KB = 1,000 bytes.

| Quantity | Calculation | Result |
|---|---|---|
| Runs, average | 50 × 10⁶ ÷ 10⁵ s | **500/s** |
| Runs, peak | 3 × average | **1,500/s** |
| Due at exactly 00:00 (assume 5 % of the schedules) | 0.05 × 10 M | **500,000** |
| Time to start them at 1,500/s | 500,000 ÷ 1,500 | 333 s ≈ 5.5 min |
| Database writes, about 4 per run | 4 × 500, 4 × 1,500 | 2,000/s, peak **6,000/s** |
| Schedules at 1 KB | 10 M × 1 KB | 10 GB |
| Run history at 500 B | 50 M × 500 B × 30 days | 25 GB/day, **750 GB** |
| Running at the same time (20 s per run) | 1,500/s × 20 s | 30,000 at peak |
| Heartbeats, one every 20 s | 30,000 ÷ 20 | 1,500/s |

What the numbers decide:

- The schedules are small. **The writes are the bottleneck**: 6,000/s are more than one relational node should carry, so we spread the data over several nodes.
- **Midnight is the real problem**, not the average. At normal peak speed, the last midnight job starts more than five minutes late.
- Heartbeats cost as much as all starts at peak. They should be cheap, and sent in batches.

## 3. API

```http
POST /v1/schedules
{ "name": "daily-invoices", "cron": "0 6 * * *", "time_zone": "Europe/Berlin",
  "target": { "queue": "billing-workers", "payload": { "report": "invoices" } },
  "timeout_s": 900, "max_attempts": 5, "priority": "normal",
  "overlap": "skip", "missed": "run_latest", "grace_s": 3600 }

201 Created
{ "id": "sch_42", "next_run_at": "2026-12-27T05:00:00Z" }
```

| Call | Meaning |
|---|---|
| `POST /v1/jobs` | one-off job with `run_at`; needs an idempotency key |
| `POST /v1/schedules/{id}/pause`, `/resume`, `/trigger` | stop, continue, start once by hand |
| `GET /v1/schedules/{id}/runs` | history with status, attempts, start and end |
| `Claim`, `Heartbeat`, `Complete` | internal calls, used by the workers |

The answer contains `next_run_at`. This small field prevents many support questions: the user sees at once whether the service understood the expression and the time zone. In December, 06:00 in Berlin is 05:00 UTC.

## 4. Data model

```sql
CREATE TABLE schedules (
    schedule_id TEXT PRIMARY KEY,
    shard       INT  NOT NULL,           -- hash(schedule_id) mod 64
    team_id     TEXT NOT NULL,
    cron        TEXT,                    -- NULL for a one-off job
    time_zone   TEXT NOT NULL,           -- 'Europe/Berlin', never '+01:00'
    settings    JSONB NOT NULL,          -- target, timeout, retries, policies
    next_run_at TIMESTAMPTZ NOT NULL,    -- an exact moment, in UTC
    status      TEXT NOT NULL            -- active | paused | done
);
CREATE INDEX due ON schedules (shard, next_run_at) WHERE status = 'active';

CREATE TABLE runs (
    run_id        TEXT PRIMARY KEY,
    schedule_id   TEXT NOT NULL,
    shard         INT  NOT NULL,
    scheduled_for TIMESTAMPTZ NOT NULL,  -- the planned moment
    run_after     TIMESTAMPTZ NOT NULL,  -- later than planned after a retry
    priority      INT  NOT NULL,         -- 1 = high
    status        TEXT NOT NULL,         -- ready | running | succeeded | failed | skipped
    attempt       INT  NOT NULL DEFAULT 0,
    lease_until   TIMESTAMPTZ,
    token         BIGINT NOT NULL DEFAULT 0,
    UNIQUE (schedule_id, scheduled_for)  -- one planned moment, one run
);
CREATE INDEX ready ON runs (shard, priority, run_after) WHERE status = 'ready';
```

The most important line is `UNIQUE (schedule_id, scheduled_for)`. Whatever goes wrong above the database, two planners can't create two runs for the same planned moment. A one-off job is simply a schedule that fires once and is then `done`, so everything below applies to it too.

**Why a relational store?** Creating the run and moving `next_run_at` forward must happen together, and the claim in section 6.2 needs row locks. Everything about one schedule lives in one shard, so no transaction crosses shards. 64 logical shards on, say, 4 nodes mean about 6,000 ÷ 4 = 1,500 writes/s per node at peak, and whole shards can move when we add nodes.

The history has other needs (large, never changed, read rarely). Partition `runs` by the day of `scheduled_for`, and drop whole partitions after 30 days. The choice of column matters: in PostgreSQL, a unique key on a partitioned table must contain the partition column. Ours does (the primary key becomes `(run_id, scheduled_for)`).

## 5. High-level design

```mermaid
flowchart TD
    U["Teams"] --> API["Schedule API"]
    API --> DB[("Schedules and runs<br/>64 shards")]
    PL["Planners<br/>each owns some shards"] -- "1 · find due schedules,<br/>create runs" --> DB
    D["Dispatchers<br/>and reaper"] -- "2 · claim ready runs<br/>5 · free expired leases" --> DB
    D <-- "3 · run + token<br/>4 · heartbeat, result" --> W["Workers<br/>of the teams"]
    L["Lock service<br/>(etcd, ZooKeeper)"] -. "who owns which shard" .-> PL
```

**One run, step by step**

1. A **planner** asks its shards every second for schedules with `next_run_at <= now()`. In one transaction, it inserts a run with the status `ready` and moves `next_run_at` to the next time.
2. A **dispatcher** claims ready runs for the workers that are connected to it and have free slots.
3. The **worker** receives the run, its id and a token, and starts the job.
4. While the job runs, the worker sends a **heartbeat** every 20 s. At the end, it reports the result.
5. The **reaper**, a small loop inside the dispatchers, looks for runs whose lease has expired and makes them `ready` again.

Planner and dispatcher are separate because they answer different questions: *when* must something run, and *who* does it? The planner must be punctual, the dispatcher must be fair. The table between them also acts as a buffer: at midnight it simply contains many `ready` rows.

**Reads** go to the same tables: `GET …/runs` uses an index on `(schedule_id, scheduled_for)`, and a replica is fresh enough for a history page.

**Do we need a message broker between them?** With a broker, the planner writes to the database **and** to the queue, which is the dual-write problem of [lesson 09](../01-fundamentals/09_message_queues_and_streaming.md). Moreover, a queue is weak at what we need here: look at a waiting job, cancel it, or change its priority. At about 375 claims/s per node (1,500 ÷ 4), the table works as a queue. Dropbox chose the other way for its task framework and put a managed queue between scheduling and execution ([Dropbox ATF, 2020](https://dropbox.tech/infrastructure/asynchronous-task-scheduling-at-dropbox)), for 10,000 tasks/s.

## 6. Deep dives

### 6.1 Finding the due jobs

The naive scheduler evaluates every cron expression once per minute. With 10 million schedules, that is a lot of work to find a few thousand due ones.

| Approach | Cost of one look | Precision | Weakness |
|---|---|---|---|
| Evaluate all expressions | 10 million | 1 min | wasteful |
| Index on the precomputed `next_run_at` | only the due rows | 1 s (polling) | an index update per run |
| Load the next 5 minutes into a timer in memory | tiny | milliseconds | changes in those 5 minutes must reach the timer |

Decision: the **index**. "What is due?" becomes a walk along the left edge of a sorted tree, and the cost no longer depends on the number of schedules. If somebody needs starts within 100 ms, add the in-memory timer on top.

```sql
BEGIN;
SELECT schedule_id, cron, time_zone, next_run_at
FROM   schedules
WHERE  shard = 17 AND status = 'active' AND next_run_at <= now()
ORDER  BY next_run_at LIMIT 500
FOR UPDATE SKIP LOCKED;

INSERT INTO runs (...) VALUES (...) ON CONFLICT DO NOTHING;   -- one per schedule
UPDATE schedules SET next_run_at = ... WHERE schedule_id = ...;
COMMIT;
```

If the planner crashes before `COMMIT`, nothing has happened, and the schedule is still due. If it crashes after, the run exists. There is no state in between in which a run could be lost.

**Who polls which shard?** Each planner holds a lease for some shards in a lock service. After a crash, its shards go to others within seconds. For a moment two planners may believe that they own shard 17. That is allowed: the row locks and the unique constraint keep the result correct. Ownership only saves duplicate work here. **Correctness comes from the database, efficiency from the lease.** It is a pattern worth remembering.

**Which clock?** Use the `now()` of the database, not of the planner. One shard then has one clock.

### 6.2 Claiming a run once: leases, heartbeats and fencing

Thousands of worker slots want jobs. Two of them must not get the same one.

```sql
UPDATE runs
SET    status = 'running', attempt = attempt + 1, token = token + 1,
       lease_until = now() + interval '60 seconds'
WHERE  run_id IN (
         SELECT run_id FROM runs
         WHERE  shard = 17 AND status = 'ready' AND run_after <= now()
         ORDER  BY priority, run_after LIMIT 20
         FOR UPDATE SKIP LOCKED)
RETURNING run_id, token;
```

`SKIP LOCKED` lets a second dispatcher step over rows that the first one is just claiming, instead of waiting for them. PostgreSQL's documentation names [queue-like tables](https://www.postgresql.org/docs/current/sql-select.html) as its purpose.

A **lease** is a claim with an end. If the worker dies, nobody has to detect the death: the lease runs out, and the reaper returns the run. A living worker extends its lease with every heartbeat.

| Lease length | Recovery after a crash | Risk |
|---|---|---|
| 10 s | fast | a short network problem starts the job a second time |
| **60 s, heartbeat every 20 s** | about a minute | two lost heartbeats are tolerated |
| 1 hour | far too late | almost none |

Now the subtle part. A worker can be alive and still lose its lease: its process is paused for 90 s, or its network is cut. The run is given to worker B. Then worker A wakes up, **does not know that time has passed**, and writes its result. Both believe that they are the only one.

No lease length prevents that. The protection must sit where the effect happens. A **fencing token** is a number that grows with every claim. The storage remembers the highest token it has seen, and [refuses writes with a lower one](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) (Kleppmann, 2016). Our own tables do this in one line:

```sql
UPDATE runs SET status = 'succeeded'
WHERE  run_id = 'r_9001' AND token = 7 AND status = 'running';   -- 0 rows: you lost the lease
```

`Visualize it` below shows the whole sequence.

### 6.3 At least once: what the job must do

Tokens protect our tables. They don't stop worker A from having sent an e-mail during its last seconds. Let's be honest about the limits:

- "Start the job" and "remember that it started" happen in two systems. A crash between them leaves you with a choice: repeat (**maybe twice**) or don't (**maybe never**).
- Kubernetes says the same about its own cron jobs: [two jobs might be created, or none, so your jobs should be idempotent](https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/).

So the scheduler gives each job what it needs to be idempotent: a **run id that stays the same in all attempts**, and the planned time. A good job uses both:

- It works for the **planned** day (`scheduled_for`), not for "today". A retry after midnight then still produces yesterday's report.
- It **replaces** its result (`invoices/2026-12-27/`) instead of appending to it.
- It passes the run id on as an idempotency key, for example to a payment provider or an e-mail service.

For jobs that can't do this, the owner sets `max_attempts: 1`. An expired lease then means `failed` and an alert, never a second start.

**Retries** wait longer each time, with a random part (jitter), as in [lesson 12](../01-fundamentals/12_resilience_patterns.md): about 30 s, 1 min, 2 min, 4 min, up to an hour. Two rules are special for schedules. Don't retry an error that will not go away, such as "file not found" or "access denied". And don't let retries run into the next planned run: for a job that runs every 5 minutes, the next run *is* the retry.

```mermaid
flowchart LR
    R["ready"] -- "claim" --> X["running"]
    X -- "success" --> S["succeeded"]
    X -- "error, lease or<br/>time limit over" --> Q{"attempts<br/>left?"}
    Q -- "yes, wait" --> R
    Q -- "no" --> F["failed<br/>alert the owner"]
    P["planned"] --> O{"previous run<br/>still running?"}
    O -- "no, or overlap allowed" --> R
    O -- "yes" --> K["skipped"]
```

### 6.4 Long jobs, hanging jobs, overlapping jobs

A heartbeat proves that the **worker** is alive, not that the **job** makes progress. A job stuck in an endless loop can send perfect heartbeats for days. So every schedule also has a hard limit, `timeout_s`. After that, the worker kills the job.

- **Jobs that run for hours** lose hours when a machine fails. They should save a checkpoint ("processed up to id 4,200,000"), and a retry continues there. Even better: split the work into many short jobs.
- **Cancelling** uses the heartbeat as well: its answer can say "stop".
- **Deployments** restart workers. The worker stops taking new runs, lets short ones finish, and hands the others back.

What if the 06:00 run is still busy when the 07:00 run is due?

| `overlap` | Meaning | Good for |
|---|---|---|
| `skip` (our default) | don't start the new one, record it as `skipped` | reports, synchronisation |
| `allow` | both run | independent work per hour |
| `replace` | stop the old one, start the new one | only the newest result counts |

Kubernetes offers the same three as `Forbid`, `Allow` and `Replace`, but its default is `Allow`. We choose `skip`, because two copies of the same job are rarely expected. The run stays in the history: a skipped run that nobody can see is a lost run.

### 6.5 Midnight, priorities and fairness

500,000 jobs want to start at 00:00. Three measures work together:

1. **Prevent the peak.** Most owners who write `0 0 * * *` mean "sometime at night". Offer them a way to say so. Google's cron accepts a [`?` in the expression](https://sre.google/sre-book/distributed-periodic-scheduling/): any value is fine, and the system picks one from a **hash of the job**, so it is the same every day. Spread over an hour, 500,000 starts are only 139/s.
2. **Order the rest.** Three priority classes. Strict order (`high` first, always) lets low priority starve during a long peak. So give the classes shares of the free slots, for example 70, 20 and 10 %, let an unused share pass to the others, and claim per class.
3. **Limit each team.** A quota for concurrent runs per team keeps the team with 100,000 jobs from filling all slots. Dispatchers take runs from the teams in turn.

Tell users the truth in the interface: "high priority: starts within 5 s; low: within 15 min at midnight".

### 6.6 Time zones and daylight saving

"Every day at 09:00" is a statement about a **clock on a wall**. In Berlin it is 08:00 UTC in January and 07:00 UTC in July. If you store only the UTC time, the job runs an hour too late all summer.

**Rule:** store the expression with the name of the zone, compute the next run in local time, and store the resulting moment in UTC. After each run, compute again. Use names such as `Europe/Berlin`: an offset such as `+01:00` knows nothing about summer.

Two nights per year need a decision. In 2027 in Berlin:

| Night | What the clock does | A job at 02:30 local time |
|---|---|---|
| 28 March | jumps from 02:00 to 03:00 | that time **does not exist** |
| 31 October | goes back from 03:00 to 02:00 | that time happens **twice**, at 00:30 and 01:30 UTC |

You can test for the first case in code: convert to UTC and back, and compare.

```python
from datetime import datetime
from zoneinfo import ZoneInfo

BERLIN, UTC = ZoneInfo("Europe/Berlin"), ZoneInfo("UTC")

def exists(local):
    back = local.replace(tzinfo=BERLIN).astimezone(UTC).astimezone(BERLIN)
    return back.replace(tzinfo=None) == local

exists(datetime(2027, 3, 28, 2, 30))   # False: the clock jumped over it
exists(datetime(2027, 3, 29, 2, 30))   # True
```

Real systems disagree about the right answer (documentation checked in December 2026):

| System | Time that doesn't exist | Time that happens twice |
|---|---|---|
| [Linux cron (cronie)](https://man7.org/linux/man-pages/man8/cron.8.html) | runs right after the jump | runs once |
| [Amazon EventBridge Scheduler](https://docs.aws.amazon.com/scheduler/latest/UserGuide/schedule-types.html) | skipped | runs once |
| Google Cloud Scheduler | jobs may ["run or not run unexpectedly"](https://cloud.google.com/scheduler/docs/configuring/cron-job-schedules) | "anomalies"; UTC is recommended |

Decision: run right after the jump, and run once at the first occurrence. A daily job then runs exactly once per calendar day. Schedules like "every 15 minutes" follow elapsed time and ignore the clock change. In the interface, warn everybody who picks a time between 02:00 and 03:00.

One more surprise: governments change time-zone rules, sometimes at short notice. After an update of the time-zone database, recompute `next_run_at` for the affected zones.

### 6.7 Missed runs

The service was down from 01:30 to 04:30. An hourly job missed three runs (02:00, 03:00, 04:00). What now?

| `missed` | At 04:30 | Good for |
|---|---|---|
| `skip` | nothing; next regular run at 05:00 | cache refresh, "good morning" messages |
| `run_latest` (default) | one run, for 04:00 | reports and synchronisation that cover everything since the last run |
| `run_all` | three runs, oldest first | hourly files, where every hour needs its own result |

`grace_s` adds a limit: with one hour, a run that is more than an hour late is recorded as `skipped`, not started. For `run_all`, choose it long enough: here, 02:00 and 03:00 would be too old. Kubernetes has the same idea (`startingDeadlineSeconds`). According to its current documentation, after more than 100 missed schedules it warns, and starts only the most recent one.

Beware of the **catch-up storm**. One hour of outage leaves 500/s × 3,600 s = 1.8 million overdue runs. With a capacity of 1,500/s and 500/s of new work, 1,000/s remain for the backlog, so it needs 30 minutes. Start new high-priority runs first, and feed in the backlog behind them.

## 7. Failure modes and operations

| What breaks | How we notice | What users see | What the system does |
|---|---|---|---|
| A planner dies | its shard leases expire | starts a few seconds late | others take over the shards |
| A worker dies | heartbeats stop | the run restarts after about a minute | reaper returns the run, `attempt + 1` |
| Lock service down | planners can't renew | nothing at first | planners keep polling their old shards, which is safe (6.1) |
| One database node down | errors on its shards | these schedules are late, others are not | fail over to the synchronous replica |
| Whole service down | the canary (see below) stops | late runs | `missed` policy, backlog behind new work |
| A bad job fails 10,000 times | failures per schedule | the owner gets **one** alert | pause the schedule after N failures in a row |

**Metrics:** the most honest one is the **start delay** (actual minus planned start) at p50 and p99 per priority. Add the age of the oldest `ready` run, the number of expired leases, and free slots per team.

**Watch for silence.** A failed run raises an alert, but a run that was never created raises nothing. Two remedies: a **canary** schedule that runs every minute and reports to an *independent* monitoring system, and a **deadline alert** per important schedule ("no success by 07:00").

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| At least once + run id | at most once | a lost run is invisible, a repeated one can be made harmless | jobs that can't be idempotent (per schedule) |
| Database table as queue | message broker | one transaction, jobs can be cancelled and reordered | several thousand claims/s per node |
| Correctness by unique key and token | a single leader chosen by consensus, as in Google's cron | no single process whose failover stops everything | few schedules, and strict "skip rather than repeat" |
| Polling an index every second | in-memory timers | simple, survives restarts | starts must be punctual to 100 ms |
| Lease of 60 s | shorter or longer | recovers in a minute, tolerates hiccups | very short jobs: 15 s |
| Missed: run the latest | run all | no storm after an outage | results per time window |

## Visualize it

Why a lease alone is not enough: worker A pauses, and the token saves the data.

```mermaid
sequenceDiagram
    participant A as Worker A
    participant S as Scheduler
    participant B as Worker B
    participant T as Storage
    S->>A: run r_9001, token 7, lease 60 s
    A->>S: heartbeat
    Note over A: paused for 90 s
    Note over S: lease over, run is ready again
    S->>B: run r_9001, token 8
    B->>T: write result, token 8
    T-->>B: ok, highest token = 8
    Note over A: wakes up, notices nothing
    A->>T: write result, token 7
    T-->>A: refused, 7 is lower than 8
    A->>S: complete r_9001, token 7
    S-->>A: refused, you lost the lease
```

**Reading the diagram:** nobody made a mistake. Worker A could not know that it was paused, and the scheduler could not know that A would come back. The run did execute twice, but only one result counts, because the storage compares numbers. If the storage can't compare tokens (an e-mail service, for example), the run id must do the job: "I have already sent r_9001".

## Common mistakes

- **Running cron on two machines "for safety".** Every job runs twice. High availability needs an agreement on who starts what.
- **A lock without an end.** The owner dies, and the job never runs again. Use leases.
- **Trusting the lease completely.** A paused process doesn't know that its lease is over. Check a token at the place of the effect.
- **Advancing `next_run_at` in a separate step.** A crash between the steps loses a run or doubles it. Use one transaction.
- **Computing with "now" inside the job.** A late run then processes the wrong day. Use the planned time.
- **Storing schedules in UTC only,** or with a fixed offset. The job shifts by an hour twice a year.
- **Starting the whole backlog at once** after an outage. The storm causes the next outage.
- **Alerting only on failures.** The worst case is a job that silently stopped running.

## Interview corner

**Q1. How do you guarantee that a job runs exactly once?**

<details><summary>Answer</summary>

You can't, if the job has effects outside your database. Between "started" and "recorded as started" a crash is always possible. Guarantee one **run record** per planned moment with a unique key, one **valid claim** at a time with a lease and a token, and make repeated execution harmless with the run id. Offer "at most once" for jobs that can't be repeated. The combination is called *effectively once*.
</details>

**Q2. Why not elect one leader that starts all jobs?**

<details><summary>Answer</summary>

That is a good design for a smaller scale, and Google's SRE book describes it: a group of replicas agrees through Paxos, only the leader launches jobs, and it records the beginning and the end of each launch with a quorum. It is easy to reason about. Its limits: one leader's throughput, and a failover that pauses all launches. After a failover, the new leader must also find out what the old one had started. With 1,500 starts/s, I split the schedules into shards and let the database enforce uniqueness per run.
</details>

**Q3. Traffic grows to 100× as many runs. What breaks first?**

<details><summary>Answer</summary>

Writes: 4 × 50,000/s = 200,000/s on average. Add shards first, since they are independent. Then reduce the writes per run: batch heartbeats per worker instead of per run, keep them in memory or in Redis and store only lease changes, and write the history to a log and object storage. At that rate a broker between planner and workers pays off, with the run table as the record of truth. The claims, not the search for due jobs, become the bottleneck.
</details>

**Q4. A team complains that its job started 4 minutes late. How do you investigate?**

<details><summary>Answer</summary>

Split the delay into its parts: planned time → run created (planner), created → claimed (dispatcher, quota, priority), claimed → started (worker, cold start). The timestamps are in the run record. Typical causes: a midnight peak with low priority, the team's own limit of concurrent runs, no free worker of this type, or a retry (look at `attempt`).
</details>

**Q5. How would you support reminders: 1 billion one-off timers, most of them days ahead?**

<details><summary>Answer</summary>

Store them in a cheap partitioned store by due day or hour, because nobody needs an index over all of them. A few hours ahead, load the next partition into the hot table with its index. Changes to far timers touch only the cold store, changes to near ones the hot table. This is the same idea as the in-memory timer in 6.1, one level higher.
</details>

## Exercises

### Exercise 1 — lease arithmetic (easy)

A lease lasts 45 s, and heartbeats come every 15 s. (a) How many heartbeats in a row may get lost? (b) A worker dies right after a heartbeat. When does another worker start the run, if the reaper looks every 10 s and `ready` runs are claimed within 1 s? (c) What does a lease of 15 s with a heartbeat every 15 s mean?

<details><summary>Solution</summary>

(a) After a successful heartbeat at time 0, the lease lasts until 45. Heartbeats at 15 and 30 may get lost; the one at 45 comes at the last moment, which is too risky. So **two**.
(b) The lease ends after 45 s, the reaper sees it up to 10 s later, and the claim takes up to 1 s: **45 to 56 s**.
(c) One slightly late heartbeat loses the lease. Healthy jobs would be started twice all the time. Rule of thumb: lease ≥ 3 × heartbeat interval.
</details>

### Exercise 2 — choose the policies (medium)

Choose `overlap`, `missed` and `max_attempts` for: (a) a job that copies the last hour of log files, one file per hour; (b) a push message "Your weekly summary is ready" on Mondays at 09:00; (c) a job that refreshes a dashboard every 5 minutes and sometimes takes 7; (d) a job that triggers the monthly transfer of salaries.

<details><summary>Solution</summary>

| | `overlap` | `missed` | `max_attempts` | Reason |
|---|---|---|---|---|
| (a) logs | `allow` | `run_all` | 5 | each hour is independent and needed; the job writes to a path per hour, so repeats are harmless |
| (b) message | `skip` | `run_latest` with a grace of a few hours | 3, with the run id as key | nobody wants it at 02:00 at night; repeats must not send twice |
| (c) dashboard | `skip` | `skip` | 1 | the next run comes in 5 minutes anyway |
| (d) salaries | `skip` | `run_latest`, plus a deadline alert | 1, or more only with an idempotency key at the bank | paying twice is worse than paying two hours late with a human watching |

For (c), also ask why it takes 7 minutes: with `skip`, it effectively runs every 10.
</details>

### Exercise 3 — the double invoice (medium)

A job creates invoices for all customers and e-mails them. Last night a worker lost its network for two minutes in the middle of the run. This morning, 3,000 customers have two e-mails with **different** invoice numbers. Explain what happened and fix it, without touching the scheduler.

<details><summary>Solution</summary>

**What happened:** worker A had handled 3,000 customers when its heartbeats stopped. The lease expired, and worker B started the same run from the beginning. It created new invoices for the first 3,000 customers. Worker A may even have continued after its network came back.

**Fix in the job:**
- Give each invoice a natural key: `UNIQUE (customer_id, billing_month)`. The second insert finds the existing invoice and its number.
- Record the e-mail per invoice, and pass the invoice id as the idempotency key to the e-mail service.
- Let the run plan small tasks (one per 500 customers) instead of one long loop. A retry then repeats little.
- Check the token, or at least the answer of the heartbeat, before each block, and stop when the lease is lost.

The scheduler did what it promises: at least once.
</details>

### Exercise 4 — jobs that wait for jobs (hard)

Teams want workflows: "when *extract* has succeeded for the day, run *transform* for 20 regions in parallel, then *load*". Extend the design.

<details><summary>Solution</summary>

- **Model:** a workflow is a directed graph without cycles. Tables: `workflow_runs` (workflow, planned time), and tasks as `runs` with a `workflow_run_id` and a counter `waiting_for` (the number of unfinished predecessors).
- **Progress:** when a task succeeds, the same transaction decreases the counter of its successors. A task whose counter reaches 0 becomes `ready`, and from there everything stays as designed: claims, leases, tokens and retries. The unique key becomes (workflow run, task name).
- **Join:** *load* starts with `waiting_for = 20`. The 20 decrements hit the same row, which is no problem at this rate. All tasks of one workflow run must live in one shard, so that the transaction stays local.
- **Failure:** if one region fails for good, mark its successors `blocked` and alert. Let people repeat only the failed task, and continue from there.
- **Backfill:** "run the last 30 days again" creates 30 workflow runs with low priority and a limit of, say, 3 at a time.
- **Build or buy?** Say aloud that this is the territory of existing workflow engines such as Apache Airflow or Temporal. Building it is justified only if the scheduler exists anyway and the needs are simple.
</details>

## Recap

- Split the problem: **planning** (when), **dispatching** (who), **executing** (what).
- A precomputed `next_run_at` with an index makes finding due jobs cheap. Create the run and advance the schedule in **one transaction**.
- The unique key (schedule, planned time) prevents double runs. Leases handle dead workers, and **fencing tokens** handle the ones that come back.
- Execution is **at least once**. Give jobs a stable run id and the planned time, and make them idempotent.
- Spread the midnight peak with a hash, share slots between priorities, and limit each team.
- Store the local time and the zone name. Decide in advance what happens in the two nights of the clock change.
- Decide per schedule what a missed run means, and drain a backlog slowly.
- Alert on silence, not only on failure.

## Go deeper

- [Distributed Periodic Scheduling with Cron (Google SRE book, chapter 24)](https://sre.google/sre-book/distributed-periodic-scheduling/) — skipping or doubling, state in Paxos, and the midnight problem.
- [How we designed Dropbox ATF: an async task framework (2020)](https://dropbox.tech/infrastructure/asynchronous-task-scheduling-at-dropbox) — a complete real design with claims, heartbeats and its guarantees.
- [Executing Cron Scripts Reliably At Scale (Slack)](https://slack.engineering/executing-cron-scripts-reliably-at-scale/) — moving from one cron machine to a scheduler service on top of a job queue.
- [How to do distributed locking (Martin Kleppmann, 2016)](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html) — the paused worker and fencing tokens, in detail.
- [Kubernetes — CronJob](https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/) — a widely used implementation with its policies and documented limits.
- [PostgreSQL — SELECT, the locking clause](https://www.postgresql.org/docs/current/sql-select.html) — `FOR UPDATE SKIP LOCKED` in the reference.

**Next:** [lesson 13 — ML system: recommendations](13_ml_system_recommendations.md).
