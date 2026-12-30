# CPU scheduling — deciding who runs next, and how Linux does it

**02 · Core CS › Operating systems · Lesson 04** · ~100 min · Level: Core · Prerequisites: [lesson 02 — Processes](02_processes.md), [lesson 03 — Threads and concurrency basics](03_threads_and_concurrency_basics.md) · updated: 2026-11-20

> **Companion lab:** [`04_cpu_scheduling_lab.ipynb`](04_cpu_scheduling_lab.ipynb) — a tick-by-tick scheduler simulator that draws Gantt charts for FCFS, SJF, SRTF, Round Robin, priority and MLFQ, and compares their metrics on the same workload.

## What you'll learn

- Define the scheduler's job and the **metrics**: turnaround, waiting, response time, throughput and CPU utilization.
- Explain **preemptive** versus **non-preemptive** scheduling and **CPU bursts**.
- Work out by hand the schedules and metrics for **FCFS, SJF, SRTF, Round Robin** and **priority** scheduling.
- Describe the **convoy effect**, **starvation** and **aging**, and the effect of the **time quantum**.
- Explain how a **multilevel feedback queue (MLFQ)** learns which jobs are short.
- Describe how **Linux** schedules today (nice values, fair sharing, EEVDF) and see it work in a measurement.

## Big picture

One checkout counter, a queue of shoppers, and the cashier must decide who is served next. Serve in arrival order and a shopper with one item waits behind someone with a full trolley. Always serve the smallest basket first and the trolley shopper may wait for ever. Every rule has winners and losers. That is **CPU scheduling**: the OS has more runnable threads than CPUs, and the **scheduler** decides which one gets a CPU, and for how long.

When it runs: whenever a thread **blocks** (waits for I/O), **exits**, becomes **ready** after waiting, or when the timer interrupt ([lesson 01](01_what_an_os_does.md)) says its slice is over. The part that actually switches is the context switch from [lesson 02](02_processes.md).

| Concept | Why it matters |
|---|---|
| Scheduling policies | decide throughput, latency and fairness of the whole machine |
| Priorities and `nice` | how you tell the OS that a job matters more or less |
| Fairness in Linux | what makes a laptop stay responsive during a compile |
| The same ideas, elsewhere | container CPU limits ([lesson 10](10_os_for_data_and_ml_engineers.md)), database and cloud job queues, load balancers |

(We say "process" below; the scheduler really schedules *threads*, [lesson 03](03_threads_and_concurrency_basics.md).)

## 1. CPU bursts, and what we want to optimise

A running program alternates between **CPU bursts** (computing) and **I/O bursts** (waiting for disk or network). Most bursts are short; a few are very long. An editor has many tiny bursts; a video encoder has a few huge ones. A scheduler may also have to guess which kind a program is.

Metrics, for each process. *Arrival* is when it became ready, *burst* is the CPU time it needs, *completion* is when it finished:

| Metric | Formula | Meaning | Lower is better? |
|---|---|---|---|
| **Turnaround time** | completion − arrival | total time in the system | yes |
| **Waiting time** | turnaround − burst | time spent ready but not running | yes |
| **Response time** | first run − arrival | how long until it first *gets* the CPU | yes |
| **Throughput** | jobs completed per unit time | work rate of the machine | higher is better |
| **CPU utilization** | fraction of time the CPU is busy | not wasted | higher is better |

Goals conflict. Interactive users care about *response* (a click must react fast); batch jobs care about *turnaround* and throughput. **Fairness** (nobody starves) is a goal of its own.

**Preemptive** schedulers can take the CPU from a running process (timer interrupt, or a more important process becoming ready). **Non-preemptive** ones let it run until it blocks or ends. Modern general-purpose OSes are preemptive.

## 2. The classic algorithms, by hand

One tiny workload for all of them: A arrives at time 0 and needs 5 units, B arrives at 1 and needs 3, C arrives at 2 and needs 1. (Time-lines are written one character per unit.)

### FCFS — first come, first served

Run in arrival order; no preemption. Simple, like a queue at a bakery.

```text
time:  0    5    8 9
       AAAAABBBC
```

A: completion 5, turnaround 5, waiting 0. B: completion 8, turnaround 7, waiting 4. C: completion 9, turnaround 7, waiting 6. **Average waiting = (0+4+6)/3 = 3.33**, average turnaround 6.33. The tiny job C waited 6 units for 1 unit of work: the **convoy effect**: short jobs queue behind a long one.

### SJF — shortest job first (non-preemptive)

When the CPU is free, run the waiting job with the **smallest burst**. A starts at 0 (nobody else has arrived); when it ends at 5, C (1) beats B (3).

```text
       AAAAACBBB
```

Waiting: A 0, C 3, B 5, **average 2.67**; turnaround average 5.67. SJF is **provably optimal for average waiting time** among non-preemptive policies. Two catches: the OS rarely *knows* the next burst (it can only estimate it from past bursts, for example with an exponential average), and long jobs can **starve** if short ones keep arriving.

### SRTF — shortest remaining time first (preemptive SJF)

Whenever a job arrives, compare its burst with what the *running* job still needs; if smaller, preempt.

```text
       ABCBAAAAA
```

At t = 1, B (3) beats A's remaining 4. At t = 2, C (1) beats B's remaining 2. C ends at 3, then B resumes (2 < 4), then A. Waiting: A 4, B 1, C 0, **average 1.67**; response 0 for everyone. SRTF is optimal for average waiting time overall, at the price of more switches (4 here) and of needing burst predictions.

### Round Robin (RR)

Each process runs for at most one **time quantum** *q*, then goes to the back of the ready queue. Preemptive and fair; the standard for time-sharing. With q = 2 (a new arrival is queued *before* a preempted process re-joins):

```text
       AABBCAABA     (A 0-2, B 2-4, C 4-5, A 5-7, B 7-8, A 8-9)
```

Waiting: A 4, B 4, C 2, **average 3.33**; response: A 0, B 1, C 2, **average 1.0**, the best of the non-clairvoyant policies here. Turnaround average 6.33, the same as FCFS: Round Robin is bad for turnaround of equal-sized jobs, because it finishes them all late together.

**The quantum matters.** If *q* is huge, RR becomes FCFS; if *q* is tiny, most time goes into context switches ([lesson 02](02_processes.md): ≈ 1–3 µs each, plus cold caches). A quantum should be a little longer than a typical short CPU burst, so most interactive bursts finish within one quantum. Typical OS slices are in the millisecond range. The lab plots response and turnaround against *q*.

### Priority scheduling

Each process has a **priority**; the CPU goes to the most important ready process (by convention on Unix a *smaller* number is more important). It can be preemptive or not. Priorities may be set from outside (the user's `nice` value, the type of process) or computed.

The danger is **starvation**: a steady stream of high-priority jobs can keep a low-priority one waiting for ever. The cure is **aging**: increase a waiting process's priority gradually, so every process eventually runs. The lab shows a low-priority job starting at t = 30 without aging and at t = 16 with it.

### Summary of the five

| Policy | Preemptive? | Favours | Weakness | Needs burst length? |
|---|---|---|---|---|
| FCFS | no | simplicity, no starvation | convoy effect, long waits for short jobs | no |
| SJF | no | lowest average waiting | starvation of long jobs, needs prediction | yes |
| SRTF | yes | lowest average waiting (optimal) | starvation, many switches | yes |
| Round Robin | yes | response time, fairness | worse turnaround, switch overhead; depends on *q* | no |
| Priority | either | important jobs | starvation, priority inversion ([lesson 05](05_synchronization.md) area) | no |

## 3. Multilevel feedback queue (MLFQ)

SJF is best but needs the future. **MLFQ** gets close *without* knowing burst lengths, by watching behaviour and keeping several queues of different priority:

```mermaid
flowchart TD
    N["New job"] --> Q0
    subgraph L["Queues, highest priority first"]
        Q0["Queue 0: small quantum, for example 2 ticks"]
        Q1["Queue 1: medium quantum, for example 4 ticks"]
        Q2["Queue 2: large quantum, for example 8 ticks"]
    end
    Q0 -->|"used its whole quantum: looks CPU-bound"| Q1
    Q1 -->|"used its whole quantum"| Q2
    Q0 -->|"blocked early: looks interactive, stays"| Q0
    Q2 -->|"periodic priority boost: everyone returns to queue 0"| Q0
```

The rules, in the spirit of the OSTEP chapter:

1. A job in a higher queue always runs before a job in a lower one (and preempts it).
2. Jobs in the same queue take turns (Round Robin).
3. A new job enters the top queue.
4. A job that uses its whole quantum moves one queue **down**; a job that gives up the CPU before the quantum ends (waiting for I/O) **stays**.
5. Every so often, all jobs go back to the top queue (**priority boost**), so a long job that sank can run and a job that changed behaviour is re-evaluated.

Why it works: a short or interactive job finishes (or blocks) while still at the top and gets fast response; a CPU hog drops to the bottom queue, where it runs in big slices that waste few switches, and never delays the short jobs. In the lab, a 30-tick hog and four 1-tick "chat" jobs: every chat job has response time 0, and the hog sinks, exactly as described. The boost fixes starvation. **Gaming** is possible: a program that does a tiny I/O just before its quantum ends would stay at the top; real systems account for the total time used at a level, not per quantum.

## 4. How Linux schedules

Linux is a general-purpose, preemptive, multi-core system, so its scheduler has three jobs: share each CPU fairly, keep interactive tasks responsive, and spread tasks over cores (**load balancing**, with one run queue per CPU).

**Policies.** Most tasks use the default policy `SCHED_OTHER` (also called `SCHED_NORMAL`, number 0). Real-time tasks use `SCHED_FIFO` or `SCHED_RR` (always beat normal tasks; need privilege), `SCHED_DEADLINE` (tasks declare runtime, period and deadline). `/proc/self/sched` on this machine reports `policy : 0` and `prio : 120` for an ordinary process: normal tasks have priorities 100–139, which correspond to **nice values** −20 to +19, nice 0 being 120.

**Fair sharing with weights.** Each nice step changes a task's **weight** by about 25%: nice 0 has weight 1024, nice 5 has 335, nice 10 has 110, nice 19 has 15. When tasks compete for a CPU they get CPU time **in proportion to their weights**. We can check that on a real machine. Two CPU-bound workers are pinned to the *same* CPU (`os.sched_setaffinity`), one with nice 0 and the other with a higher nice value, and they count loop iterations for 3 seconds. Their share of the iterations is their share of the CPU:

| Competitors | CPU share measured | Share predicted from the weights |
|---|---|---|
| nice 0 vs nice 0 | 50% / 50% | 1024 : 1024 = 50 / 50 |
| nice 0 vs nice 5 | 75% / 25% | 1024 : 335 = 75 / 25 |
| nice 0 vs nice 10 | 90% / 10% | 1024 : 110 = 90 / 10 |
| nice 0 vs nice 19 | 98% / 2% | 1024 : 15 = 98 / 2 |

*(Setup: Linux 7.0.0, Python 3.14.4, 12 cores, both workers pinned to CPU 0, 3 seconds each; repeat runs differ by a point or two.)*

**What just happened:** the measured split matches the weight arithmetic. `nice` is not "priority" in the strict sense of the textbook (the lower-priority job still runs); it is a **share**. This is why a `nice 19` background job barely disturbs your foreground work but still progresses when the CPU is otherwise idle.

**From CFS to EEVDF.** From Linux 2.6.23 (2007) to 6.5 the default policy was the **Completely Fair Scheduler (CFS)**. Its idea: give every task a **virtual runtime** that grows as it uses the CPU (slower for heavy-weight tasks); always run the task with the smallest virtual runtime. Imagine each task owes the CPU nothing and the scheduler picks whoever has had the least. As of **November 2026**, the kernel documentation says Linux **began replacing CFS with EEVDF (Earliest Eligible Virtual Deadline First) in version 6.6**, and the documented scheduler is now EEVDF ([kernel docs](https://docs.kernel.org/scheduler/sched-eevdf.html)); this machine runs 7.0. The EEVDF idea in four steps:

1. Each task has a **lag**: how much CPU time it is *owed* (positive) or has taken *too much* of (negative), compared with its fair share.
2. A task is **eligible** if its lag is zero or positive.
3. Each eligible task has a **virtual deadline**: roughly "when it would finish its next slice if it ran at its fair share"; a **shorter requested slice** gives an earlier deadline.
4. The scheduler runs the **eligible task with the earliest virtual deadline**.

The gain over CFS: latency-sensitive tasks can ask for short slices and get the CPU sooner *without* a pile of heuristics, while the long-run CPU share still follows the weights. Details (how sleeping tasks keep or lose lag, the slice length knobs) change between kernel versions; read the kernel documentation for your version before relying on them.

**Multi-core.** Each CPU has its own run queue; the kernel periodically moves tasks between them (**load balancing**) while trying to keep a task on the same core to protect its cache (**affinity**) and to respect the layout of cores that share caches or memory nodes (NUMA). You can restrict tasks yourself with `taskset`, or limit a container's share with cgroups ([lesson 10](10_os_for_data_and_ml_engineers.md)).

## Visualize it

Where each policy sits between its two goals, using the numbers from the five-job lab workload (smaller is better on both axes):

```mermaid
flowchart LR
    subgraph Throughput_and_waiting["Low average waiting time"]
        SRTF1["SRTF: 5.6"]
        PRIO["Priority: 5.6"]
        SJF1["SJF: 7.4"]
    end
    subgraph Fairness_and_response["Low average response time"]
        MLFQ1["MLFQ: 1.8"]
        PRIO2["Priority: 3.4"]
        SRTF2["SRTF: 3.8"]
        RR1["Round Robin q3: 4.2"]
    end
    subgraph Weak_on_both["Weak on both here"]
        FCFS1["FCFS: waiting 10.6 and response 10.6"]
    end
```

**Reading the diagram:** these are the lab's averages for one particular workload (five jobs of 2–9 units), not a law of nature. The shape of the result is what to remember: size-aware policies (SRTF, SJF) win on waiting, feedback and time-slicing policies (MLFQ, RR) win on response, and plain FCFS wins nothing except simplicity. No policy is best on every column; run the lab with your own jobs to see the trade-offs move.

## Common mistakes

- **Mixing up waiting time and turnaround time.** Turnaround = completion − arrival; waiting = turnaround − burst. A job's waiting time is only the part spent ready but *not running*.
- **Ignoring arrival times when tracing SJF/SRTF.** Only jobs that have *arrived* can be chosen. At t = 0 SJF must run A even though C is shorter, because C is not there yet.
- **Wrong tie-breaking in Round Robin.** When a quantum expires at the same instant a new job arrives, the usual convention puts the new job in the queue *before* the preempted one. State your convention in an exam answer.
- **Believing SJF/SRTF are practical as stated.** They need to know the future burst length; real systems predict it from history or use MLFQ.
- **Claiming a priority scheduler is fair.** Without aging it can starve low-priority jobs for ever. Name the problem *and* the cure (aging).
- **Thinking a bigger quantum is always better (or smaller).** Too large and Round Robin degenerates into FCFS with poor response; too small and context switches eat the CPU. Choose it from the typical burst length.
- **Treating `nice` as an absolute priority.** In Linux it sets a *weight*: nice 19 against nice 0 still gets about 2% of the CPU (measured above), not zero.
- **Saying "Linux uses CFS" without a date.** CFS was the default until 6.5; since 6.6 the kernel has been moving to EEVDF. Say which kernel version you mean.
- **Forgetting that context switches are not free in the textbook formulas.** The Gantt charts assume zero cost; real schedulers lose time on every switch ([lesson 02](02_processes.md)), which is what limits tiny quanta.

## Interview corner

**Q1. What are the main scheduling criteria, and which conflict?**

<details><summary>Answer</summary>

CPU utilization, throughput, turnaround time, waiting time and response time (plus fairness). They conflict: favouring short jobs lowers average waiting time but may starve long jobs; small time slices improve response time but add context-switch overhead and hurt throughput and turnaround. An interactive system optimises response; a batch system optimises throughput.
</details>

**Q2. Compare FCFS, SJF and Round Robin.**

<details><summary>Answer</summary>

FCFS is simplest and starvation-free but suffers the convoy effect (short jobs wait behind a long one). SJF gives the minimum average waiting time but needs the burst length in advance and can starve long jobs. Round Robin gives each process a fixed time quantum in turn: fair and good response time, no need to know burst lengths, but a worse average turnaround and context-switch overhead; with a huge quantum it becomes FCFS.
</details>

**Q3. What is the convoy effect?**

<details><summary>Answer</summary>

Many short jobs wait behind one long CPU-bound job in a non-preemptive FCFS queue, so average waiting time is high and I/O devices sit idle while the short I/O-bound jobs are stuck. Preemption (Round Robin, SRTF) or shortest-first ordering removes it.
</details>

**Q4. What is starvation, and how does aging fix it?**

<details><summary>Answer</summary>

Starvation is a ready process never getting the CPU because others keep taking precedence (low-priority jobs under priority scheduling; long jobs under SJF/SRTF). Aging gradually raises the priority of a process the longer it waits, so eventually it becomes the most important one and runs.
</details>

**Q5. How do you choose the time quantum in Round Robin?**

<details><summary>Answer</summary>

It trades response time against overhead. The quantum should be much larger than the context-switch time (so overhead stays at a few percent) and a bit larger than a typical interactive CPU burst (so most interactive jobs finish a burst within one quantum). Too large: RR behaves like FCFS and response suffers. Too small: the CPU spends its time switching. Real systems use millisecond-scale slices.
</details>

**Q6. Explain the multilevel feedback queue.**

<details><summary>Answer</summary>

Several ready queues with different priorities and quanta. New jobs start in the top queue; a job that uses its whole quantum is demoted, a job that blocks before the quantum ends stays. Interactive and short jobs therefore stay at high priority with good response time, and CPU-bound jobs sink to lower queues. Higher queues preempt lower ones. A periodic boost returns all jobs to the top to prevent starvation and adapt to changing behaviour. It approximates SJF without knowing burst lengths.
</details>

**Q7. How does the Linux scheduler work?**

<details><summary>Answer</summary>

Each CPU has its own run queue and normal tasks are scheduled by a fair-share policy: tasks get CPU time in proportion to weights derived from their `nice` value (each nice step is about 25% in weight). Until Linux 6.5 this was CFS, which always ran the task with the smallest virtual runtime; since 6.6 the kernel has been replacing it with EEVDF, which runs the eligible task (non-negative lag) with the earliest virtual deadline, so tasks with short slices get low latency. Real-time policies (`SCHED_FIFO`, `SCHED_RR`, `SCHED_DEADLINE`) take precedence over normal tasks, and the kernel load-balances tasks between CPUs while respecting affinity.
</details>

## Exercises

### Exercise 1 — compute the metrics (easy)

Jobs: P1 arrives 0 and needs 4; P2 arrives 1 and needs 2; P3 arrives 2 and needs 1. With **FCFS**, give each job's completion, turnaround and waiting time, and the average waiting time.

<details><summary>Solution</summary>

Order P1, P2, P3. P1 runs 0–4, P2 4–6, P3 6–7.

| Job | Completion | Turnaround | Waiting |
|---|---|---|---|
| P1 | 4 | 4 | 0 |
| P2 | 6 | 5 | 3 |
| P3 | 7 | 5 | 4 |

Average waiting = (0 + 3 + 4) / 3 = **2.33**.
</details>

### Exercise 2 — same jobs, SRTF (medium)

Use the jobs of Exercise 1 with **SRTF**. Give the time-line and the average waiting time. Is it better than FCFS?

<details><summary>Solution</summary>

t = 0 P1 starts (4). At t = 1, P2 (2) is shorter than P1's remaining 3, so P2 runs 1–3. At t = 2, P3 (1) is shorter than P2's remaining 1? They are equal (1 and 1): keep the running job (no needless switch), so P2 runs on until 3. Then P3 (1) beats P1 (3): P3 runs 3–4; then P1 runs 4–7.

Time-line: `P1 P2 P2 P3 P1 P1 P1` (P1 0–1, P2 1–3, P3 3–4, P1 4–7).
Completion: P2 3, P3 4, P1 7. Turnaround: P1 7, P2 2, P3 2. Waiting: P1 3, P2 0, P3 1. Average waiting = **1.33**, better than FCFS's 2.33, because the short jobs overtake the long one.
</details>

### Exercise 3 — Round Robin by hand (medium)

Three jobs arrive at time 0 with bursts 6, 3, 2 (in that order). Round Robin with q = 2. Draw the time-line and compute the average response time and average waiting time.

<details><summary>Solution</summary>

Time-line: A 0–2, B 2–4, C 4–6 (C done at 6), A 6–8, B 8–9 (B done at 9), A 9–11 (A done at 11).

Completion: A 11, B 9, C 6. Turnaround = completion (all arrive at 0): 11, 9, 6. Waiting = turnaround − burst: A 5, B 6, C 4 → average **5.0**. Response: A 0, B 2, C 4 → average **2.0**.
</details>

### Exercise 4 — pick the policy (medium)

For each situation choose a policy and say why: (a) an interactive desktop where users type and click; (b) a batch cluster that processes thousands of equally important jobs of known length overnight; (c) a hard real-time controller for a car's brakes; (d) a general-purpose server that cannot know job lengths in advance.

<details><summary>Solution</summary>

(a) **MLFQ or Round Robin-style fair sharing** (Linux's EEVDF with short slices for interactive tasks): response time matters most. (b) **SJF/shortest-first**: lengths are known and the goal is average turnaround and throughput; preemption is unnecessary. (c) A **real-time policy** with guaranteed deadlines (fixed-priority or deadline scheduling, such as `SCHED_DEADLINE`): predictability matters more than average speed. (d) **MLFQ** (or a fair-share scheduler with weights): it adapts to job behaviour without knowing lengths.
</details>

### Exercise 5 — predict a Linux CPU share (hard)

On one CPU, three CPU-bound tasks run: nice 0 (weight 1024), nice 5 (weight 335) and nice 10 (weight 110). What fraction of the CPU does each get over a long time? If the nice 10 task alone needs 10 CPU-seconds, how long does it take in wall-clock time while the others keep running? Show the calculation.

<details><summary>Solution</summary>

Total weight = 1024 + 335 + 110 = 1469. Shares: nice 0 → 1024/1469 = **69.7%**; nice 5 → 335/1469 = **22.8%**; nice 10 → 110/1469 = **7.5%**. The nice 10 task gets 7.5% of the CPU, so 10 CPU-seconds take about 10 / 0.075 ≈ **133 seconds** of wall-clock time while the others keep running. (When another task finishes, the shares are recomputed and the remaining ones speed up.)
</details>

### Exercise 6 — why does RR with tiny quanta lose? (hard)

A system has context-switch cost c = 0.5 ms. Compute the fraction of CPU time lost to switching for time quanta of 1 ms, 10 ms and 100 ms, assuming every quantum is fully used and followed by a switch. Which would you pick for a desktop?

<details><summary>Solution</summary>

Overhead = c / (q + c). For q = 1 ms: 0.5/1.5 = **33%**. For q = 10 ms: 0.5/10.5 = **4.8%**. For q = 100 ms: 0.5/100.5 = **0.5%**. A desktop wants good response but low waste; about **10 ms** is a typical compromise: under 5% overhead while a user perceives no delay. With 100 ms and 10 runnable tasks, a task might wait a full second for its next turn, which feels sluggish.
</details>

## Recap

- The scheduler picks which ready thread runs next. Metrics: **turnaround**, **waiting**, **response**, throughput, utilization; they conflict.
- **FCFS** is simple but has the convoy effect; **SJF/SRTF** minimise average waiting but need burst lengths and can starve long jobs; **Round Robin** gives fair, responsive service, with a quantum that must be chosen well; **priority** scheduling needs **aging** against starvation.
- **MLFQ** learns job behaviour: new jobs start high, CPU hogs are demoted, a periodic boost prevents starvation.
- Linux shares CPUs **in proportion to weights** derived from `nice` (verified: nice 0 vs nice 10 gives 90% / 10%).
- Linux's default scheduler was CFS until 6.5; **EEVDF** began replacing it in **6.6** (kernel documentation, as of November 2026).
- The simulator in the lab lets you test any policy on your own workload.

## Go deeper

- [OSTEP — Scheduling: Introduction](https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-sched.pdf) — the metrics and FCFS, SJF, STCF and Round Robin with worked timelines.
- [OSTEP — Scheduling: The Multi-Level Feedback Queue](https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-sched-mlfq.pdf) — the five MLFQ rules and why each one exists.
- [OSTEP — Scheduling: Proportional Share](https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-sched-lottery.pdf) — lottery scheduling, stride scheduling and the CFS idea.
- [Linux kernel docs — EEVDF Scheduler](https://docs.kernel.org/scheduler/sched-eevdf.html) — the official description of lag, eligibility and virtual deadlines.
- [Linux man page — sched(7)](https://man7.org/linux/man-pages/man7/sched.7.html) — scheduling policies, priorities and nice values as the kernel exposes them.
- [Linux man page — nice(2)](https://man7.org/linux/man-pages/man2/nice.2.html) — what the nice value means and its range.

**Next:** [lesson 05 — Synchronization](05_synchronization.md).
