# Deadlocks — when everyone waits and nobody can move

**02 · Core CS › Operating systems · Lesson 06** · ~100 min · Level: Core · Prerequisites: [lesson 02 — Processes](02_processes.md), [lesson 05 — Synchronization](05_synchronization.md) · updated: 2026-11-20

## What you'll learn

- Define **deadlock** and state the **four necessary conditions** (Coffman conditions).
- Draw and read a **resource-allocation graph** and say when a cycle means deadlock.
- Choose among the four strategies: **prevention, avoidance, detection and recovery, ignoring it**.
- Run **Banker's algorithm** by hand: compute the *Need* matrix, find a safe sequence, and decide whether to grant a request.
- Solve the **dining philosophers** problem in two ways and explain why each works.
- Tell **deadlock**, **livelock** and **starvation** apart, and apply **lock ordering** in real code.

## Big picture

Four cars arrive at a crossroads at the same moment, each one turning left across the next car's lane. Each driver is waiting for the car on their right to move, and no one will move first. Every driver is polite and rule-abiding, and the traffic stops for ever.

That is a **deadlock**: a set of threads (or processes) in which **each one holds something and is waiting for something that another one in the set holds**. None of them can proceed, and none of them will release what it holds, because releasing happens only after finishing. It is the main way that the tools of [lesson 05](05_synchronization.md) go wrong.

| Problem | What is happening | Is anyone running? | Fix in one line |
|---|---|---|---|
| **Deadlock** | a cycle of threads each waiting for another's resource | no, all are blocked | break one of the four conditions |
| **Livelock** | threads keep reacting to each other and changing state, but make no progress | yes, busy doing nothing useful | add randomness or an order |
| **Starvation** | one thread is passed over again and again | others run fine | fairness (queues, aging) |

Where it shows up: **databases** detect deadlocks between transactions and kill one (the transactions lesson of the databases track); **multi-threaded services** deadlock when two code paths take the same locks in opposite orders; **distributed systems** deadlock across machines (two services each waiting on the other's response). The kernel itself has a checker for it (`lockdep`) that has caught many bugs before release.

## 1. What a deadlock needs: the four conditions

In 1971 Coffman, Elphick and Shoshani showed that a deadlock can happen only if **all four** of the following hold at the same time. They are *necessary*; together, with a cycle, they are *sufficient* for resources with a single instance each.

| # | Condition | In plain words | Example |
|---|---|---|---|
| 1 | **Mutual exclusion** | a resource can be used by only one thread at a time | a mutex; a printer |
| 2 | **Hold and wait** | a thread holds one resource while waiting for another | holds lock A, asks for lock B |
| 3 | **No preemption** | a resource cannot be taken away; its holder must release it | the kernel cannot snatch a mutex from a thread |
| 4 | **Circular wait** | there is a cycle of threads, each waiting for the next one's resource | T1 waits for T2 waits for T1 |

Break **any one** and deadlock is impossible. All the strategies in this lesson are ways of breaking one of these four, or of dodging the situation in which they all meet.

### A real deadlock in Python

Two threads take two locks in opposite orders. To keep the demo from hanging for ever, each thread waits with a **timeout** and reports what happened (the timeouts differ, 0.3 s and 0.8 s, so that the outcome is the same each time):

```python
a, b = threading.Lock(), threading.Lock()

def worker(first, second, name, wait, log):
    with first:
        time.sleep(0.1)                       # let the other thread take its first lock
        if second.acquire(timeout=wait):
            log[name] = "got both locks"; second.release()
        else:
            log[name] = f"gave up after {wait} s"
```

```text
opposite order (T1: a then b, T2: b then a): {'T1': 'gave up after 0.3 s', 'T2': 'got both locks'}
same order     (both: a then b)            : {'T1': 'got both locks', 'T2': 'got both locks'}
```

(Output from Python 3.14.4, Linux 7.0.0.)

**What just happened:** in the first run T1 holds `a` and wants `b`, while T2 holds `b` and wants `a`: a circular wait. With plain `with b:` both would block for ever. Here T1 timed out after 0.3 s, **released `a` on the way out**, and that let T2 finish, so the deadlock was broken by *giving up a resource* (breaking "no preemption" by hand). In the second run both threads ask for `a` first, so one of them simply waits for the other: there is no cycle, so no deadlock. The code is identical except for the order, which is the whole lesson in two lines.

## 2. Resource-allocation graphs

A **resource-allocation graph** (RAG) makes the four conditions visible. There are two kinds of nodes, **threads** (circles) and **resources** (squares). Two kinds of edges:

- **request edge** `Thread → Resource`: the thread is waiting for the resource;
- **assignment edge** `Resource → Thread`: the resource is held by the thread.

Here is the deadlock from section 1, with one instance of each resource:

```mermaid
flowchart LR
    T1(("T1")) -->|"requests"| B["Lock b"]
    B -->|"held by"| T2(("T2"))
    T2 -->|"requests"| A["Lock a"]
    A -->|"held by"| T1
```

Follow the arrows: T1 → b → T2 → a → T1. That is a **cycle**, and with one instance per resource, **a cycle means deadlock**. Now a graph with a path but no cycle:

```mermaid
flowchart LR
    T1(("T1")) -->|"requests"| B["Lock b"]
    B -->|"held by"| T2(("T2"))
    T2 -->|"requests"| C["Lock c"]
    C -->|"held by"| T3(("T3"))
```

T1 waits for T2, which waits for T3, but T3 is not waiting for anything: it will finish, release `c`, and the chain unwinds. **No cycle, no deadlock.**

The rules to remember:

| Graph | Meaning |
|---|---|
| no cycle | no deadlock |
| cycle, every resource has **one** instance | deadlock |
| cycle, some resources have **several** instances | *maybe* deadlock (a thread outside the cycle may free an instance) |

The multi-instance case is why graphs are not enough for resources like "5 database connections", and why the matrix algorithms in section 5 exist.

## 3. Four ways to deal with deadlock

| Strategy | Idea | Cost | Used by |
|---|---|---|---|
| **Ignore it** ("ostrich algorithm") | assume it is rare; if the system hangs, restart | none, until it happens | most general-purpose OSes for user resources |
| **Prevention** | design so that one of the four conditions can never hold | restricts how resources are used | lock ordering in application code |
| **Avoidance** | grant a request only if the system stays in a *safe state* | needs advance knowledge of maximum needs | rarely in practice (Banker's algorithm is the teaching example) |
| **Detection and recovery** | allow deadlock, find it, break it | detection cost, lost work | databases, some distributed systems |

Ignoring is a rational choice when deadlocks are rare and the cost of a check is high: the cost of preventing them is paid by every program every second, while the cost of a restart is paid rarely. Most operating systems do this for application-level locks, which is why *you*, the programmer, are the deadlock-prevention system.

## 4. Prevention: break one condition

**Break mutual exclusion.** Make resources shareable: read-only files, lock-free data structures, or give a **spooler** the printer so that jobs queue instead of lock it. Not always possible: a writer to a file needs exclusivity.

**Break hold and wait.** Ask for everything at once (all-or-nothing), or release everything before asking for more. Example: `with acquire_all(a, b, c):` that either gets all locks or none. Cost: low utilisation (resources held long before use) and possible starvation of the thread that needs many things.

**Break no preemption.** If a thread cannot get a lock, it releases the ones it holds and tries again later (this is what the `timeout` in section 1 did). Works for resources whose state can be saved and restored (CPU registers, memory pages), badly for a half-written file. Watch for livelock (section 8).

**Break circular wait: lock ordering.** Give every resource a number and require that threads acquire resources **in increasing order**. A cycle needs some thread to wait for a *lower* number while holding a higher one, which the rule forbids. This is the cheap, practical technique used in real code:

```python
# One global rule: always take the lock with the smaller id first.
def transfer(src, dst, amount):
    first, second = sorted((src, dst), key=lambda acct: acct.id)
    with first.lock:
        with second.lock:
            src.balance -= amount
            dst.balance += amount
```

Without the `sorted`, `transfer(A, B)` in one thread and `transfer(B, A)` in another can deadlock exactly like section 1: the order of locks follows the *argument order*, not a global rule. With it, both threads lock the lower id first, so one waits for the other and the cycle cannot form. The same trick fixes the dining philosophers below.

| Condition broken | Technique | Typical downside |
|---|---|---|
| Mutual exclusion | shareable resources, spooling | not possible for everything |
| Hold and wait | request all at once | wasted resources, starvation |
| No preemption | back off and retry (`try_lock`, timeouts) | lost work, livelock |
| Circular wait | **global lock order** | must be known and followed everywhere |

## 5. Avoidance: safe states and Banker's algorithm

Prevention is blunt: it forbids some perfectly safe schedules. **Avoidance** is subtler: each thread declares in advance the **maximum** it may ever need, and the OS grants a request only if the system **stays safe**.

- A state is **safe** if there exists at least one order, a **safe sequence**, in which every thread can run to completion even if all of them ask for their maximum, because each one in turn can be given what it needs from what is free plus what earlier finishers returned.
- An **unsafe** state does not *have* a deadlock yet; it only means that a deadlock *might* happen, depending on how the threads behave.

```mermaid
flowchart TD
    subgraph all["All possible states"]
        subgraph unsafe["Unsafe states"]
            D["Deadlocked states"]
        end
        S["Safe states"]
    end
```

(Safe states never lead to deadlock; deadlocked states are a subset of unsafe states; avoidance keeps the system out of the unsafe region.)

**Banker's algorithm** (Dijkstra, 1965) is named after a banker who never lends out cash if he could not still satisfy every customer's agreed credit limit. It tracks, for *n* threads and *m* resource types:

| Name | Shape | Meaning |
|---|---|---|
| **Available** | vector of m | free instances of each resource |
| **Max** | n × m | the most each thread may ever need |
| **Allocation** | n × m | what each thread holds now |
| **Need** | n × m | **Max − Allocation**: what each may still ask for |

### Worked example

Three resource types A, B, C with 10, 5 and 7 instances in total, and five threads. The standard textbook numbers:

| | Allocation (A B C) | Max (A B C) | **Need = Max − Allocation** |
|---|---|---|---|
| P0 | 0 1 0 | 7 5 3 | 7 4 3 |
| P1 | 2 0 0 | 3 2 2 | 1 2 2 |
| P2 | 3 0 2 | 9 0 2 | 6 0 0 |
| P3 | 2 1 1 | 2 2 2 | 0 1 1 |
| P4 | 0 0 2 | 4 3 3 | 4 3 1 |

Total allocated: A = 7, B = 2, C = 5, so **Available = (10−7, 5−2, 7−5) = (3, 3, 2)**.

**The safety algorithm.** Start with `Work = Available`. Repeatedly find a thread whose Need is ≤ Work, pretend it runs to the end and returns its whole Allocation (`Work = Work + Allocation`), and mark it finished. If all can finish, the state is safe, and the order is a safe sequence.

| Step | Work before | Pick | Need ≤ Work? | Work after (+ its Allocation) |
|---|---|---|---|---|
| 1 | 3 3 2 | P0 | 7 4 3 no | (skip) |
| 1 | 3 3 2 | **P1** | 1 2 2 yes | 3 3 2 + 2 0 0 = **5 3 2** |
| 2 | 5 3 2 | P0 | 7 4 3 no | (skip) |
| 2 | 5 3 2 | P2 | 6 0 0 no | (skip) |
| 2 | 5 3 2 | **P3** | 0 1 1 yes | 5 3 2 + 2 1 1 = **7 4 3** |
| 3 | 7 4 3 | **P0** | 7 4 3 yes | 7 4 3 + 0 1 0 = **7 5 3** |
| 4 | 7 5 3 | **P2** | 6 0 0 yes | 7 5 3 + 3 0 2 = **10 5 5** |
| 5 | 10 5 5 | **P4** | 4 3 1 yes | 10 5 5 + 0 0 2 = **10 5 7** |

Everyone finished and Work ends at the system total (10, 5, 7), a good check. The state is **safe** with safe sequence **⟨P1, P3, P0, P2, P4⟩**. (Other sequences, such as ⟨P1, P3, P4, P0, P2⟩, are also safe: a safe sequence is not unique.)

**The resource-request algorithm.** When thread *i* asks for a vector *Request*:

1. If Request > Need[i], error: the thread broke its declared maximum.
2. If Request > Available, the thread must **wait** (not enough free right now).
3. Otherwise *pretend* to grant it (`Available −= Request; Allocation[i] += Request; Need[i] −= Request`) and run the safety algorithm. If the new state is safe, **grant**; if not, **undo the pretend step and make the thread wait**.

Here is the algorithm run on the table above (a short Python version of exactly these steps; the program is not part of the lesson's labs):

```text
safe sequence: ['P1', 'P3', 'P0', 'P2', 'P4']
P1 asks (1,0,2): grant (safe sequence ['P1', 'P3', 'P0', 'P2', 'P4'])
P4 asks (3,3,0): deny: granting it would leave an unsafe state
P0 asks (0,2,0): grant (safe sequence ['P3', 'P1', 'P0', 'P2', 'P4'])
```

**What just happened:** each request was tried **separately against the original table**. P1's request (1, 0, 2) fits in Need and in Available (3, 3, 2); after pretending, Available is (2, 3, 0) and a safe sequence still exists, so it is granted. P4 asking for (3, 3, 0) *is* available right now, so a plain "is there enough?" check would say yes, but afterwards Available would be (0, 0, 2) and **no thread's Need fits**: unsafe, so Banker's algorithm refuses even though nothing would be deadlocked at that very instant. That is the difference between avoidance and detection: avoidance refuses a request that *could* lead to trouble.

Why this is rarely used in practice: threads almost never know their maximum demand in advance, the number of threads changes all the time, and the algorithm must run on every request. It remains the standard way to *understand* safe states, and similar reservation ideas appear in schedulers and admission control (a service that refuses a job it could not finish within its quota).

## 6. Detection and recovery

If the system allows deadlocks, it must find and repair them.

**Detection.** With one instance of each resource, search the **wait-for graph** (the resource graph with resource nodes removed: an edge T1 → T2 means T1 waits for something T2 holds) for a **cycle**, for example with a depth-first search, in O(n²) or O(V + E). With several instances use a matrix algorithm like the safety algorithm above, with *Request* (what threads are currently waiting for) in place of *Need*. When to run it: on every blocked request (accurate, costly), periodically, or when CPU use drops suspiciously.

```mermaid
flowchart LR
    subgraph rag["Resource graph"]
        R1(("T1")) --> RB["b"] --> R2(("T2")) --> RA["a"] --> R1
    end
    subgraph wfg["Wait-for graph"]
        W1(("T1")) --> W2(("T2")) --> W1
    end
```

**Recovery** options:

| Option | How | Cost |
|---|---|---|
| **Kill all** deadlocked processes | simple | lots of lost work |
| **Kill one at a time** until the cycle is gone | choose the victim by priority, work done, resources held, cost to restart | repeated detection |
| **Preempt resources** | take a resource from a victim and give it to another; roll the victim back to a checkpoint | needs rollback support; the same thread may be chosen again (starvation, so count rollbacks) |

**Databases do exactly this.** A database lets transactions lock rows, keeps a wait-for graph and, when it finds a cycle, **aborts one transaction as the victim** (an error such as "deadlock detected" in PostgreSQL), and the application is expected to **retry** it. PostgreSQL does not search at once; it waits `deadlock_timeout` (1 second by default) before checking, because most waits end by themselves. The lesson for application code is the same as for the OS: either keep a global lock order, or be ready to retry.

## 7. Dining philosophers

Five philosophers sit at a round table. Between each pair lies **one fork**, so there are five forks. A philosopher alternates between thinking and eating, and to eat needs **both** the left and the right fork.

```mermaid
flowchart TD
    P0(("Phil 0")) --- F0["fork 0"] --- P1(("Phil 1")) --- F1["fork 1"] --- P2(("Phil 2")) --- F2["fork 2"] --- P3(("Phil 3")) --- F3["fork 3"] --- P4(("Phil 4")) --- F4["fork 4"] --- P0
```

**The naive solution:** pick up the left fork, then the right, eat, put both down. If all five pick up their left fork at the same moment, each now holds one fork and waits for the right one, which belongs to the neighbour: **all four conditions hold at once** (forks are exclusive, each philosopher holds one and waits for another, nobody lets go, and the waiting is circular).

Three standard cures, each breaking a different condition:

| Cure | Condition broken | How |
|---|---|---|
| **Resource ordering**: number the forks 0–4; each philosopher picks up the **lower-numbered fork first** | circular wait | philosopher 4 has forks 4 and 0, so picks 0 first, which breaks the symmetry: someone always gets both forks |
| **Limit the diners**: a semaphore lets at most **4** philosophers try to eat at once | the circle needs 5 | with 4 seated, at least one can get two forks |
| **All-or-nothing**: pick up both forks or none (inside a mutex) | hold and wait | nobody ever holds one fork while waiting |

Notice that the first cure *is* the lock-ordering rule from section 4. The problem is a model of any program in which threads need several locks, which is nearly all of them.

## 8. Livelock and starvation

**Livelock.** Two people meet in a corridor; each steps aside to let the other pass, and both step the same way; each steps back the other way; and so on. Nobody is blocked (they are both busy), but nobody progresses. In code: two threads that each *back off and retry* (the "no preemption" cure) in lockstep, or two network nodes retransmitting at the same moment and colliding again. The fix is **randomness** (random back-off: Ethernet and TCP-based retry loops use random or exponential delays), or **an order** that breaks symmetry.

**Starvation.** A thread is perfectly able to run but is never chosen: low-priority threads in a priority scheduler ([lesson 04](04_cpu_scheduling.md), fixed by *aging*), writers in a readers-preference lock ([lesson 05](05_synchronization.md)), the thread that always loses a spin race. Deadlock is a special case of waiting for ever; starvation is waiting for ever *because of the policy*, not because of a cycle. Prevention: **fairness**: FIFO queues, aging, bounded waiting.

## Visualize it

Which strategy for which situation, as a decision flow:

```mermaid
flowchart TD
    Q["You use more than one lock or resource"] --> A{"Can you give every lock a global order?"}
    A -->|"yes"| O["Prevention: always acquire in that order"]
    A -->|"no"| B{"Can the thread back off and retry?"}
    B -->|"yes"| T["Use try-lock or timeouts, with random back-off to avoid livelock"]
    B -->|"no"| C{"Can a manager see the whole picture?"}
    C -->|"yes"| D["Detection and recovery: wait-for graph, abort a victim, retry"]
    C -->|"no"| E["Redesign: fewer locks, one lock for the group, message passing"]
```

**Reading the diagram:** start with the cheapest tool. A global lock order costs nothing at run time. Timeouts and retries are a safety net for places where order cannot be known (locks inside plugins, callbacks). Detection needs a central component that sees every wait, which is why databases do it and your threads do not. If none of these fits, reduce the number of locks that need to be held together.

## Common mistakes

- **Taking locks in different orders in different functions.** `transfer(a, b)` and `transfer(b, a)` lock in opposite orders. Sort the locks by a stable key (id, address) before acquiring.
- **Calling unknown code while holding a lock.** A callback, a listener or a virtual method may take other locks. Release your lock first (copy what you need), or document and enforce the order.
- **Locking the same non-reentrant lock twice in one thread.** A function holding the lock calls another function that locks it again; the thread deadlocks with *itself*. Use a re-entrant lock only if the design truly needs it, preferably restructure.
- **Thinking "no cycle in my code, no deadlock".** Resources include **database row locks, file locks, thread-pool slots and bounded queues**. A pool where all workers wait for a result that only a (full) pool can compute is a classic hidden deadlock.
- **Using a timeout as the whole design.** Timeouts convert hangs into errors, but they hide the cause and invite livelock. Log which lock timed out and fix the order.
- **Retrying in lockstep.** Backing off by the same fixed delay makes the collision repeat. Add jitter.
- **Believing Banker's algorithm is how real systems work.** It needs maximum demands up front; real systems use ordering, timeouts and detection.
- **Confusing unsafe with deadlocked.** An unsafe state *may* lead to deadlock; it is not a deadlock yet. A deadlocked state is always unsafe.
- **Holding a lock across blocking I/O or a network call.** Not a deadlock by itself, but it builds the long waits in which cycles form.
- **Debugging by adding print statements.** They change timing and hide the bug. Use a thread dump (for Python, `faulthandler.dump_traceback_later` or `py-spy dump`), a debugger or a lock-order checker (Linux `lockdep`, ThreadSanitizer's deadlock detector).

## Interview corner

**Q1. What is a deadlock, and what are the four necessary conditions?**

<details><summary>Answer</summary>

A deadlock is a state in which a set of threads are all blocked, each waiting for a resource held by another thread in the set, so none can ever proceed. It needs all four of: **mutual exclusion** (resources are used by one thread at a time), **hold and wait** (a thread holds a resource while waiting for another), **no preemption** (resources cannot be forcibly taken) and **circular wait** (a cycle of threads, each waiting for the next). Remove any one and deadlock cannot occur.
</details>

**Q2. How do you prevent deadlocks in practice?**

<details><summary>Answer</summary>

The practical answer is to break circular wait with a **global lock order**: every code path acquires locks in the same order (for instance sorted by id), so a cycle cannot form. Other measures: hold as few locks as possible and for as short a time as possible, never call unknown code while holding a lock, use `try_lock` with a timeout and back off (with jitter), and prefer higher-level tools such as queues or a single lock for the group of data. For databases, access rows in a consistent order and retry the transaction when the database reports a deadlock.
</details>

**Q3. Does a cycle in a resource-allocation graph always mean deadlock?**

<details><summary>Answer</summary>

Only when every resource in the cycle has a single instance. With several instances per resource type a cycle is necessary but not sufficient: a thread outside the cycle may finish and release an instance that breaks the wait. Then you need the matrix-based detection or safety algorithm instead of cycle-finding.
</details>

**Q4. What is a safe state? Is an unsafe state a deadlock?**

<details><summary>Answer</summary>

A state is safe if there is some order (a safe sequence) in which each thread can be given what it may still need and run to completion, with earlier threads returning their resources. Safe states cannot deadlock. An unsafe state is not itself a deadlock; it is a state from which a deadlock *can* occur depending on future requests. Avoidance algorithms refuse any request that moves the system into an unsafe state.
</details>

**Q5. Walk me through Banker's algorithm.**

<details><summary>Answer</summary>

Keep Available, Max, Allocation and Need = Max − Allocation. On a request: reject if it exceeds Need; make the thread wait if it exceeds Available; otherwise pretend to grant it and run the safety check. The safety check sets Work = Available, then repeatedly finds a thread with Need ≤ Work, adds its Allocation back to Work and marks it finished. If all threads finish, the state is safe and the request is granted; otherwise the pretend step is undone and the thread waits. It is rarely used in real systems because maximum needs are not known in advance and the check costs O(m·n²) per request.
</details>

**Q6. How do the dining philosophers get deadlocked, and how do you fix it?**

<details><summary>Answer</summary>

If every philosopher picks up the left fork first, all can hold one fork and wait for the other: a circular wait. Fixes: order the forks and always take the lower-numbered one first (breaks circular wait); allow at most four philosophers to sit at once (the circle cannot close); or pick up both forks atomically, all or nothing (breaks hold and wait); or make one philosopher left-handed. The first fix is the lock ordering used in real programs.
</details>

**Q7. What is the difference between deadlock, livelock and starvation?**

<details><summary>Answer</summary>

In a deadlock the threads are blocked and make no progress. In a livelock they are running and reacting to each other but still make no progress (two people repeatedly stepping aside in the same direction); random back-off fixes it. In starvation a thread is ready but is never given the resource because others keep being preferred; fairness or aging fixes it. Deadlock needs a cycle; starvation is a policy problem and can affect one thread while others progress.
</details>

## Exercises

### Exercise 1 — name the condition (easy)

A program has two threads. T1 does `lock(a); lock(b)`. T2 does `lock(b); lock(a)`. Which of the four conditions does each of the following changes break? (a) T2 is changed to `lock(a); lock(b)`. (b) T1 uses `try_lock(b)` and releases `a` if it fails. (c) Both threads take a single global lock `g` instead of `a` and `b`.

<details><summary>Solution</summary>

(a) **Circular wait**: both threads use the same order. (b) **No preemption / hold and wait**: the thread gives up what it holds instead of waiting while holding, so it no longer waits while holding; with this answer either name is accepted, but mention the livelock risk if both retry in lockstep. (c) **Hold and wait** (a thread never holds one lock while waiting for another) and, in a sense, circular wait, because there is only one resource. The price is less parallelism.
</details>

### Exercise 2 — read the graph (easy)

Resources r1 and r2 have one instance each. Edges: r1 → T1 (held by), T1 → r2 (requests), r2 → T2 (held by), T2 → r3 (requests), r3 (one instance) → T3 (held by), T3 is not waiting for anything. Is there a deadlock?

<details><summary>Solution</summary>

No. The chain is T1 waits for T2 (through r2), T2 waits for T3 (through r3), and T3 is running. There is no cycle, so no deadlock: T3 will finish and release r3, then T2 will finish, then T1.
</details>

### Exercise 3 — Banker's safety check (medium)

Two resource types (X, Y), total (6, 4). Three threads: P0 holds (1, 1) and has maximum (4, 2); P1 holds (2, 1) with maximum (3, 3); P2 holds (1, 1) with maximum (5, 3). Compute Available and Need, and find a safe sequence or show that none exists.

<details><summary>Solution</summary>

Allocated: X = 1 + 2 + 1 = 4, Y = 1 + 1 + 1 = 3, so **Available = (2, 1)**. Need: P0 = (3, 1), P1 = (1, 2), P2 = (4, 2).

Work = (2, 1). P0 needs (3, 1): X = 3 > 2, no. P1 needs (1, 2): Y = 2 > 1, no. P2 needs (4, 2): no. **No thread can finish, so the state is unsafe** (no safe sequence), even though nothing is deadlocked yet. A request that left the system here must be refused.
</details>

### Exercise 4 — a request decision (medium)

Using the worked table of section 5 (Available = (3, 3, 2)), thread P2 asks for (2, 0, 0). Should Banker's algorithm grant it? Explain step by step.

<details><summary>Solution</summary>

Step 1: Request (2, 0, 0) ≤ Need[P2] = (6, 0, 0). Step 2: Request ≤ Available (3, 3, 2). Step 3: pretend: Available = (1, 3, 2); P2's Allocation = (5, 0, 2), Need = (4, 0, 0). Safety: P1 needs (1, 2, 2) ≤ (1, 3, 2): yes, Work = (3, 3, 2). P3 needs (0, 1, 1): yes, Work = (5, 4, 3). P4 needs (4, 3, 1): yes, Work = (5, 4, 5). P0 needs (7, 4, 3): X = 7 > 5 no; P2 needs (4, 0, 0): yes, Work = (10, 4, 7). P0: yes. The sequence ⟨P1, P3, P4, P2, P0⟩ works, so the state is safe and the request is **granted**.
</details>

### Exercise 5 — fix the code (hard)

```python
def transfer(src, dst, amount):
    with src.lock:
        with dst.lock:
            src.balance -= amount
            dst.balance += amount
```

Explain the bug, give two fixes, and say what each costs.

<details><summary>Solution</summary>

**Bug:** `transfer(A, B, 10)` in one thread and `transfer(B, A, 5)` in another take the locks in opposite orders: classic circular wait. Also `transfer(A, A, 1)` locks the same non-reentrant lock twice and hangs.

**Fix 1: global lock order.** Lock the account with the smaller id first (`first, second = sorted((src, dst), key=lambda a: a.id)`), and handle `src is dst` separately. Cost: none at run time; every function that takes two account locks must follow the rule.

**Fix 2: one lock for the whole bank** (or per branch). Simple and deadlock-free but serialises all transfers. A third option is a try-lock with random back-off, which avoids ordering but can livelock and wastes work.
</details>

### Exercise 6 — design: a thread-pool deadlock (hard)

A web server uses a pool of 8 worker threads. Handling a request sometimes submits a sub-task to the same pool and **waits for its result**. Under heavy load the server freezes with all 8 workers idle-looking and CPU near 0. Explain what happened, which of the four conditions are present, and how to fix it.

<details><summary>Solution</summary>

When 8 requests are being handled, all 8 workers are busy, and each is waiting for a sub-task that is queued in the same pool: no worker is free to run it. Every worker holds a "slot" (mutual exclusion) while waiting for another slot (hold and wait), slots are not taken away (no preemption), and the waiting is circular (a worker waits for a task that waits for a worker). Fixes: use a **separate pool** for sub-tasks (an order between pools), do not block a worker on the result of another task in the same pool (use callbacks or async code), or make the pool larger than the maximum nesting depth. A timeout converts the freeze into an error, which is a safety net rather than a cure.
</details>

## Recap

- A deadlock needs **mutual exclusion, hold and wait, no preemption and circular wait**; breaking any one prevents it.
- In a **resource-allocation graph** a cycle means deadlock when each resource has one instance; otherwise it only signals a possible deadlock.
- Four strategies: **ignore, prevent, avoid, detect and recover**. Application code relies on **prevention by lock ordering**; databases rely on **detection and retry**.
- A **safe state** has a safe sequence; an unsafe state is not yet a deadlock. **Banker's algorithm** grants a request only if the resulting state is safe, using Available, Max, Allocation and Need.
- **Dining philosophers** are saved by ordering the forks, by limiting the diners to four, or by taking both forks at once.
- **Livelock** is busy without progress (fix: random back-off); **starvation** is policy unfairness (fix: aging, FIFO).

## Go deeper

- [OSTEP — Common Concurrency Problems](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-bugs.pdf) — the deadlock chapter: the four conditions and the prevention techniques, with real bug studies.
- [OSTEP — Semaphores](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-sema.pdf) — the dining philosophers with semaphores, and the broken-symmetry solution.
- [Linux kernel docs — Runtime locking correctness validator (lockdep)](https://docs.kernel.org/locking/lockdep-design.html) — how the kernel detects lock-order cycles automatically.
- [Dining philosophers problem (Wikipedia)](https://en.wikipedia.org/wiki/Dining_philosophers_problem) — the history and the solutions by Dijkstra and Chandy–Misra.
- [Banker's algorithm (Wikipedia)](https://en.wikipedia.org/wiki/Banker%27s_algorithm) — the data structures and a worked example to compare with this lesson.
- [PostgreSQL docs — Explicit locking: deadlocks](https://www.postgresql.org/docs/current/explicit-locking.html#LOCKING-DEADLOCKS) — how a production database detects deadlocks and what to do about them.

**Next:** [lesson 07 — Memory management](07_memory_management.md).
