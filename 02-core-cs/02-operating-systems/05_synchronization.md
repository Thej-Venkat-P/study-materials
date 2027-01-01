# Synchronization — making threads share data without breaking it

**02 · Core CS › Operating systems · Lesson 05** · ~110 min · Level: Core · Prerequisites: [lesson 02 — Processes](02_processes.md), [lesson 03 — Threads and concurrency basics](03_threads_and_concurrency_basics.md), [lesson 04 — CPU scheduling](04_cpu_scheduling.md) · updated: 2026-11-20

> **Companion lab:** [`05_synchronization_lab.ipynb`](05_synchronization_lab.ipynb) — enumerate every interleaving of a shared counter, trigger a real race and fix it with a lock, limit concurrency with a semaphore, and build a producer-consumer buffer and a readers-writers lock.

## What you'll learn

- Explain a **race condition** with a step-by-step interleaving, and identify the **critical section**.
- State the three requirements for a correct critical-section solution: **mutual exclusion, progress, bounded waiting**.
- Explain how locks are built from **atomic hardware instructions**, and the difference between a **spinlock** and a **sleeping mutex**.
- Use **mutexes, semaphores and condition variables**, and say when each is the right tool.
- Describe a **monitor** and why it is safer than raw locks.
- Solve **producer–consumer** and **readers–writers**, and recognise **priority inversion**.

## Big picture

Two people share a bank account and each, at the same moment, deposits cash at a different branch. Each teller reads the balance (100), adds the deposit (+10 and +20) and writes the new balance back. If the second write lands after both reads, one deposit vanishes. No one did anything "wrong"; the steps simply *interleaved*.

In [lesson 03](03_threads_and_concurrency_basics.md) you saw that threads share memory, which is what makes them useful. This lesson is the price list: when threads touch shared data, you must make the *order of operations* safe. **Synchronization** is the set of tools the OS and the language give you for that.

| Tool | One-line idea | Analogy |
|---|---|---|
| **Mutex (lock)** | only one thread inside a region at a time | the key to a single bathroom |
| **Semaphore** | a counter of available permits; wait when zero | a car park with N spaces |
| **Condition variable** | sleep until some condition becomes true | waiting for the "your table is ready" buzzer |
| **Monitor** | data + the lock that guards it + its conditions, bundled | a counter where one clerk serves one customer at a time |

Where it shows up later: **deadlocks** ([lesson 06](06_deadlocks.md)) are what happens when locks are used badly; databases (the transactions lesson in the databases track) solve the same problem for data on disk; Python's `threading` and `queue` modules, Java's `synchronized`, Go's channels are all built from these ideas.

## 1. Race conditions

An operation that looks like one step in your language is often several steps for the machine. The increment `counter += 1` is really:

1. **load** the value of `counter` into a CPU register,
2. **add** 1 to the register,
3. **store** the register back into `counter`.

If thread T1 and thread T2 both run it, and the OS switches between them at the wrong moment:

```mermaid
sequenceDiagram
    participant T1 as Thread 1
    participant M as counter in memory
    participant T2 as Thread 2
    T1->>M: load, gets 0
    T2->>M: load, gets 0
    T1->>M: store 1
    T2->>M: store 1
    Note over M: Two increments, final value 1. One update was lost.
```

A **race condition** is a bug where the result depends on the relative timing of threads. The code that touches the shared data is the **critical section**.

How likely is the bad timing? The lab enumerates all interleavings of two threads doing load, add, store: there are 20, and only the 2 *serial* ones (one thread completes before the other starts) are correct; the other **18 lose an update**. On a real machine the bad ones are rarer, because the OS usually lets a thread finish its few instructions before switching, which is the nasty part: races pass tests and fail in production. (A barrier can make the unlucky moment certain, so that a test finds it: [Parking lot](../../10-system-design/04-low-level-design/03_parking_lot.ipynb), step 7.) Here is a real race with real threads (four threads, 500 increments each). A `time.sleep(0)` inside the increment makes the unlucky switch likely (otherwise on current Python versions it is very hard to trigger, though the logical error is still there). `add_safe` is the same code wrapped in a lock:

```python
def add_unsafe(self):
    tmp = self.value          # load
    time.sleep(0)             # the thread may be switched out here
    self.value = tmp + 1      # store

def add_safe(self):
    with self.lock:
        self.add_unsafe()
```

```text
add_unsafe  expected 2000, correct: False, lost some: True
add_safe    expected 2000, correct: True, lost some: False
```

**What just happened:** the unsafe version lost increments in every run (the exact final value changes from run to run, so we print only the fact). The safe version, which differs only by `with self.lock:`, produced exactly 2000 each time. Output from Python 3.14.4, Linux 7.0.0.

## 2. The critical-section problem

We want a protocol of the form:

```text
entry section      <- ask permission
  critical section <- touch the shared data
exit section       <- give permission back
remainder section
```

A correct solution must satisfy three requirements:

| Requirement | Meaning | Violated by |
|---|---|---|
| **Mutual exclusion** | at most one thread is inside the critical section | no lock at all |
| **Progress** | if the section is free and someone wants in, one of the waiting threads gets in without unbounded delay; threads outside the section cannot block others | a lock that is never released after a crash; strict "your turn / my turn" alternation |
| **Bounded waiting** | a thread cannot be passed over for ever by others | an unfair lock that lets the same thread win again and again (starvation) |

(An extra practical requirement: it must work whatever the speed or number of CPUs.) Software-only solutions exist (**Peterson's algorithm** for two threads) but modern CPUs reorder memory accesses, so real systems use *hardware atomic instructions* instead.

## 3. Hardware support: atomic instructions

An **atomic** operation executes as one indivisible step: no other CPU can see it half done. Two classics:

- **test-and-set**: atomically write 1 to a flag and return its *old* value.
- **compare-and-swap (CAS)**: atomically, "if the variable equals `expected`, set it to `new` and report success; otherwise change nothing and report failure".

With test-and-set you can build a **spinlock**:

```python
# pseudo-code, not runnable: test_and_set is one atomic hardware instruction
def acquire(flag):
    while test_and_set(flag) == 1:   # someone else holds it: keep trying
        pass                         # "spin" (busy-wait)

def release(flag):
    flag = 0
```

A spinlock wastes CPU while waiting, so it only makes sense for **very short** critical sections on **multi-core** machines (the kernel uses them inside interrupt handlers, where sleeping is not allowed). General-purpose locks, **mutexes**, instead **put the waiting thread to sleep** (state Waiting, [lesson 02](02_processes.md)) and wake it when the lock is released; the CPU goes to someone else.

| | **Spinlock** | **Sleeping mutex** |
|---|---|---|
| Waiting | busy loop, burns CPU | thread blocks, CPU is free |
| Cost when uncontended | tiny | tiny (atomic operation, no system call) |
| Cost when contended | wasted cycles | a context switch (microseconds) |
| Best for | very short sections, kernel code | everything else |

Modern mutexes mix both: try an atomic operation first (no kernel involvement), and only on contention ask the kernel to sleep. On Linux the kernel primitive is the **futex** ("fast user-space mutex"). We can see it with `strace`: one thread holds a Python lock for 0.2 s while the main thread tries to take it (addresses replaced by `0x…`, lines trimmed):

```text
$ strace -f -e trace=futex python3 fx.py
[pid A] futex(0x…, FUTEX_WAIT_BITSET_PRIVATE|FUTEX_CLOCK_REALTIME, 0, NULL, ...  <unfinished ...>
[pid B] futex(0x…, FUTEX_WAKE_PRIVATE, 1) = 1
waited 0.15 s for the lock
```

**What just happened:** the waiting thread asked the kernel to put it to sleep until the lock word changes (`FUTEX_WAIT`); the thread holding the lock woke it with `FUTEX_WAKE` when it released. No futex calls are needed when the lock is free, which is why uncontended locks are cheap. (The real trace has more lines for thread start-up; `waited 0.15 s` is the remaining hold time.)

## 4. Mutex locks

A **mutex** (mutual exclusion lock) has two operations, `acquire` (also *lock*) and `release` (*unlock*). `acquire` blocks if someone holds it; `release` lets one waiter in. Rules that prevent most bugs:

- **Only the holder releases it.** The same thread that acquired it.
- **Release on every path.** Use the language's scoped form, so an exception cannot leave the lock held: `with lock:` in Python, `synchronized` in Java, RAII guards in C++ and Rust.
- **Keep critical sections short** and never do slow I/O inside them: every waiter is stuck behind it.
- **Guard the data, not the code.** Decide *which lock protects which variable* and use that lock at **every** access, reads included.

```python
lock = threading.Lock()
balance = 100

def deposit(x):
    global balance
    with lock:                 # acquire; released automatically at the end of the block
        balance = balance + x
```

## 5. Semaphores

A **semaphore** (Dijkstra, 1965) is an integer counter with two atomic operations:

- `wait()` (also *P*, `acquire`): if the counter is above 0, decrement it and go on; otherwise **sleep** until it is.
- `signal()` (also *V*, `release`): increment the counter and wake one sleeping thread, if any.

Two uses:

1. **Counting resources.** `Semaphore(3)` initially holds 3 permits: at most 3 threads are inside at once (3 database connections, 3 printers). The lab measured the peak number of threads inside: **3** with `Semaphore(3)` and **1** with `Semaphore(1)`, against "all of them" with no gate. A semaphore with value 1 is a **binary semaphore**, and acts as a lock.
2. **Ordering events.** A semaphore starting at 0 makes one thread wait until another says "done":

```python
ready = threading.Semaphore(0)       # no permits yet

def producer():
    prepare_data()
    ready.release()                  # signal: the data is ready

def consumer():
    ready.acquire()                  # blocks until the producer released
    use_data()
```

A mutex is *owned* (only the thread that locked it should unlock it); a semaphore has no owner (any thread may signal), which is why it can be used for signalling between threads and a mutex cannot.

## 6. Condition variables

Sometimes a thread must wait for a **condition** about shared data ("the queue is not empty") rather than for a lock. Spinning (checking over and over) wastes the CPU. A **condition variable** lets the thread sleep until another thread signals that something changed. It is always used *together with a mutex* that protects the data the condition is about:

```mermaid
flowchart TD
    A["Acquire the mutex"] --> B{"Is the condition true?"}
    B -->|"no"| C["wait: atomically release the mutex and sleep"]
    C --> D["Woken by notify: reacquire the mutex"]
    D --> B
    B -->|"yes"| E["Use the shared data"]
    E --> F["Release the mutex"]
```

```python
# waiting side                              # signalling side
with cond:                                  with cond:
    while not queue:      # WHILE, not IF       queue.append(item)
        cond.wait()                             cond.notify()
    item = queue.popleft()
```

**Why `while`, not `if`?** When a waiting thread wakes up, the condition may be false again: another thread may have grabbed the item first, a **spurious wakeup** may have occurred (allowed by the specification), or `notify_all` woke more threads than there are items. So re-check the condition in a loop. This single rule prevents the most common condition-variable bug.

`wait()` releases the mutex and goes to sleep as *one* atomic step, otherwise a notification could slip in between ("lost wakeup"). `notify()` wakes one waiter, `notify_all()` wakes all (they re-check their conditions and the wrong ones sleep again).

## 7. Monitors

A **monitor** bundles shared data, the operations on it, one implicit lock (only one thread inside the monitor at a time) and its condition variables into one unit. The data can only be reached through the monitor's methods, so you cannot forget to lock. Java's `synchronized` methods with `wait()`/`notify()` are monitors; in Python the usual pattern is a class holding its state, a lock and conditions, as the `BoundedBuffer` below does. The benefit is **encapsulation**: the locking rules live in one place instead of being scattered over the program.

## 8. Classic problems

### 8.1 Producer–consumer (bounded buffer)

Producers add items to a buffer of fixed capacity; consumers remove them. Rules: a producer waits while the buffer is **full**, a consumer waits while it is **empty**, and the buffer itself must not be corrupted by simultaneous access. With semaphores (the textbook solution) three of them are needed:

```python
empty = Semaphore(N)    # free slots, starts at the capacity
full = Semaphore(0)     # filled slots, starts at 0
mutex = Lock()          # protects the buffer structure

def put(item):
    empty.acquire()                 # wait for a free slot
    with mutex: buffer.append(item)
    full.release()                  # one more filled slot

def get():
    full.acquire()                  # wait for an item
    with mutex: item = buffer.popleft()
    empty.release()                 # one more free slot
    return item
```

The order of the two acquires matters: if `put` took `mutex` *before* `empty`, a producer could sleep holding the mutex while waiting for a slot that only a consumer (who needs the mutex) can free: a **deadlock** ([lesson 06](06_deadlocks.md)). With a mutex and condition variables the same thing is:

```python
class BoundedBuffer:                           # a tiny monitor
    def __init__(self, capacity):
        self.items, self.capacity = deque(), capacity
        self.lock = threading.Lock()
        self.not_full = threading.Condition(self.lock)    # two conditions share one lock
        self.not_empty = threading.Condition(self.lock)

    def put(self, item):
        with self.not_full:
            while len(self.items) >= self.capacity:
                self.not_full.wait()
            self.items.append(item)
            self.not_empty.notify()

    def get(self):
        with self.not_empty:
            while not self.items:
                self.not_empty.wait()
            item = self.items.popleft()
            self.not_full.notify()
            return item
```

In the lab this was run with 3 producers, 2 consumers and a buffer of 5 slots: all 120 items arrived exactly once, nothing deadlocked, and a buffer of capacity 3 with no consumer stopped the producer at exactly 3 items. In real Python code use `queue.Queue(maxsize=n)`, which is this class, tested and finished.

### 8.2 Readers–writers

Many threads read shared data; a few write it. Readers do not interfere with each other, so they can read **together**; a writer needs **exclusive** access. One lock for everything would serialise readers needlessly. A readers-writers lock allows many readers or one writer. The design question is **who gets priority**:

| Variant | Behaviour | Risk |
|---|---|---|
| **Readers-preference** | a new reader may enter while others read, even if a writer waits | writers can **starve** under a constant stream of readers |
| **Writers-preference** | once a writer waits, no new readers enter | readers can starve |
| **Fair** (queue order) | requests served in arrival order | lower concurrency, but nobody starves |

The lab builds the readers-preference version with one condition variable and checks that several readers were inside together while a writer was never inside with anybody. Databases use the same idea in "shared" and "exclusive" locks (databases track, transactions lesson).

### 8.3 Dining philosophers (preview)

Five philosophers sit at a round table with a fork between each pair; each needs *both* neighbouring forks to eat. If everyone grabs the left fork first, everyone waits for the right one for ever: deadlock. It is the standard illustration of lock-ordering problems, solved in lesson 06.

## 9. Things that go wrong

- **Deadlock.** Thread 1 holds lock A and waits for B; thread 2 holds B and waits for A. Nobody moves. Prevention: always take locks in the same global order, hold as few as possible ([lesson 06](06_deadlocks.md)).
- **Priority inversion.** A low-priority thread holds a lock that a high-priority thread needs; a medium-priority thread keeps running and prevents the low one from finishing and releasing it, so the high-priority thread is effectively waiting behind the medium one. The best-known case is the **Mars Pathfinder** lander in 1997, whose computer kept resetting until engineers enabled **priority inheritance**, where the lock holder temporarily borrows the priority of the highest waiter. ([Account by Mike Jones, 1997](https://www.cs.cornell.edu/courses/cs614/1999sp/papers/pathfinder.html)).
- **Lock granularity.** One big lock around everything is simple but serialises all threads; many fine-grained locks give more parallelism but more bugs (ordering, deadlock). Start coarse, measure, then refine.
- **Forgetting a path.** A lock released on the success path but not on an exception path stays locked for ever. Use `with`.
- **Locks do not compose.** Calling code that takes locks while you hold a lock invites deadlock; and a function that needs the lock being called by a function that already holds it hangs forever (unless the lock is *reentrant*, like Python's `RLock`).
- **Memory visibility.** Without synchronisation, one thread's write may not become visible to another for a while, or be seen in a different order, because CPUs and compilers reorder. Locks and atomics also act as **memory barriers** that fix this.

## Visualize it

Which tool for which problem:

```mermaid
flowchart TD
    S["Shared state, several threads"] --> Q1{"What do you need?"}
    Q1 -->|"keep a piece of data consistent"| M["Mutex: guard the data and take the lock at every access"]
    Q1 -->|"allow at most N at once"| Sem["Counting semaphore: N permits"]
    Q1 -->|"wait until a condition about data becomes true"| CV["Condition variable plus the mutex that guards the data"]
    Q1 -->|"hand data from threads to threads"| Qu["Thread-safe queue: it already contains the lock and conditions"]
    Q1 -->|"many readers, rare writers"| RW["Readers-writers lock"]
    M --> Rule["Always release on every path: use with or synchronized"]
    CV --> Rule2["Always wait in a while loop"]
```

**Reading the diagram:** the best answer is usually the *highest-level* tool that fits: use a queue before building a buffer, a buffer before a condition variable, a condition variable before a raw semaphore. Lower-level tools give more freedom and more ways to be wrong.

## Common mistakes

- **Assuming `x += 1` is atomic.** It is load, add, store. In Python (with the GIL) it rarely breaks, which hides the bug; in C, Java or free-threaded Python it breaks quickly. Protect it with a lock or use an atomic or thread-safe type.
- **Locking only some of the accesses.** A lock protects data only if *every* reader and writer takes it. One unlocked read can see half-updated state.
- **Using `if` instead of `while` around `wait()`.** Wakeups can be spurious or stolen. Always re-check the condition in a loop.
- **Waiting without holding the mutex, or signalling a condition without changing the data first.** The condition variable is only a notification; the real state lives in the shared data guarded by the mutex.
- **Holding a lock while doing slow work** (a network call, a disk read, a sleep). Every other thread queues behind it. Copy what you need, release, then work.
- **Acquiring locks in different orders in different places.** This is how deadlocks start. Define one global lock order and respect it.
- **Releasing a lock you never acquired, or twice.** It raises an error in Python and is undefined behaviour in C. `with` prevents both.
- **Using a spinlock for long waits**, or a sleeping lock where sleeping is forbidden (interrupt handlers). Match the tool to the wait length.
- **Believing a larger critical section is "safer".** It is more correct only if the invariant needs it; otherwise it just removes parallelism. Protect exactly the data that must change together.
- **"It worked in testing."** Races depend on timing; absence of failure is not evidence. Reason about interleavings, use stress tests with many threads, and race detectors (such as ThreadSanitizer).

## Interview corner

**Q1. What is a race condition? Give an example.**

<details><summary>Answer</summary>

A bug where the outcome depends on the unpredictable interleaving of threads accessing shared data. Example: two threads run `counter += 1`; each loads 0, adds 1 and stores 1, so one increment is lost (the result is 1, not 2). The increment is load, add, store, three steps that can interleave. The fix is to make the read-modify-write atomic with a lock or an atomic instruction.
</details>

**Q2. What is a critical section, and what must a solution guarantee?**

<details><summary>Answer</summary>

A critical section is code that accesses shared data and must not be run by more than one thread at once. A solution must give mutual exclusion (only one inside), progress (if nobody is inside and someone wants in, a waiting thread is allowed in without indefinite postponement, and threads outside cannot block it) and bounded waiting (no thread is passed over indefinitely, so no starvation).
</details>

**Q3. Mutex versus semaphore?**

<details><summary>Answer</summary>

A mutex is a lock with an owner: the thread that locked it must unlock it; it provides mutual exclusion. A semaphore is a counter with `wait`/`signal`, no owner; a counting semaphore limits access to N units of a resource, and a semaphore initialised to 0 is a signalling mechanism between threads. A binary semaphore behaves like a mutex but without the ownership rule (and without features such as priority inheritance that mutexes can have).
</details>

**Q4. Spinlock versus mutex: when would you use each?**

<details><summary>Answer</summary>

A spinlock busy-waits; it is cheap when the lock is held only for a few instructions on a multi-core machine (kernel code, interrupt handlers), because no context switch is needed. It wastes CPU if the wait is long and is a disaster on a single CPU where the holder cannot run while the waiter spins. A mutex puts the waiter to sleep, which costs a context switch but frees the CPU: the right default for user code and anything that may wait longer than a switch takes.
</details>

**Q5. Why must `wait()` on a condition variable be called in a loop?**

<details><summary>Answer</summary>

Because the thread must re-check the condition after waking. Between the notification and the thread reacquiring the mutex, another thread may have consumed the item or invalidated the condition; wakeups can also be spurious (permitted by POSIX and Python's implementation), and `notify_all` wakes threads whose condition is still false. Using `while (!condition) wait();` is always correct, `if` is not.
</details>

**Q6. Explain the producer–consumer problem and a solution.**

<details><summary>Answer</summary>

Producers put items into a bounded buffer, consumers take them out. Constraints: producers block when it is full, consumers block when it is empty, and access to the buffer must be mutually exclusive. Semaphore solution: `empty` (free slots, initial N), `full` (items, initial 0) and a `mutex`; `put` does `wait(empty); lock; add; unlock; signal(full)`, `get` does `wait(full); lock; remove; unlock; signal(empty)`. Acquiring the mutex before the counting semaphore deadlocks. The same with a mutex and two condition variables (`not_full`, `not_empty`), each waited on in a `while` loop.
</details>

**Q7. What is priority inversion and how is it solved?**

<details><summary>Answer</summary>

A high-priority task waits for a lock held by a low-priority task, and a medium-priority task preempts the low-priority one, so the high-priority task is delayed by a task of lower priority than itself. Mars Pathfinder (1997) suffered from it. Solutions: **priority inheritance** (the lock holder temporarily runs at the priority of the highest waiter), **priority ceiling** protocols, or avoiding shared locks between tasks of different priorities.
</details>

## Exercises

### Exercise 1 — find the race (easy)

```python
tickets = 1
def buy(user):
    global tickets
    if tickets > 0:          # check
        # (processing...)
        tickets -= 1         # act
        print(user, "got the last ticket")
```

Two threads call `buy("A")` and `buy("B")` at the same time. What can go wrong, and how do you fix it?

<details><summary>Solution</summary>

**Check-then-act race:** both threads can pass `tickets > 0` before either decrements, so both print "got the last ticket" and `tickets` becomes −1 (overselling). Fix: make check and update one critical section with a lock:

```python
lock = threading.Lock()
def buy(user):
    global tickets
    with lock:
        if tickets > 0:
            tickets -= 1
            print(user, "got the last ticket")
```
</details>

### Exercise 2 — which interleaving? (easy)

Thread 1 and thread 2 each do `load, add, store` on a shared counter starting at 0. List a schedule that ends with 2 and one that ends with 1, using the notation `1L 1A 1S` for thread 1's steps.

<details><summary>Solution</summary>

Ends with **2**: `1L 1A 1S 2L 2A 2S` (thread 1 completes first). Ends with **1**: `1L 2L 1A 1S 2A 2S` (both load 0; thread 1 stores 1; thread 2 stores its own 0+1 = 1). Any schedule where one thread's load happens before the other's store but after the other's load is also bad; only the two serial orders give 2.
</details>

### Exercise 3 — semaphore design (medium)

A server may have at most 5 simultaneous database connections but receives hundreds of requests. Write pseudo-code with a semaphore so each request uses a connection and returns it, even if the query raises an exception.

<details><summary>Solution</summary>

```python
pool = threading.Semaphore(5)

def handle(request):
    with pool:                         # acquire a permit; release on exit, even on exceptions
        conn = get_connection()
        run_query(conn, request)
```

The 6th request blocks in `acquire` until one of the five finishes. `with` guarantees the release. (If the connections themselves are objects, a queue of connection objects does both jobs: taking one is the acquire.)
</details>

### Exercise 4 — fix the producer–consumer (medium)

This bounded buffer sometimes crashes with an `IndexError` or hangs. Name two bugs.

```python
def get(self):
    with self.cond:
        if not self.items:
            self.cond.wait()
        item = self.items.popleft()
        return item
```

<details><summary>Solution</summary>

1. **`if` instead of `while`:** after being woken, another consumer may already have taken the item, so `popleft()` raises `IndexError` on an empty deque. Use `while not self.items: self.cond.wait()`.
2. **No `notify` after removing an item:** producers waiting for free space are never woken, so they hang once the buffer has filled. After `popleft()`, notify the producers (`self.cond.notify()` or `notify_all()` on a single shared condition, or a separate `not_full` condition).
</details>

### Exercise 5 — readers-writers starvation (hard)

In the readers-preference lock a writer waits while readers keep arriving and overlapping. Describe how you would change the lock so that writers cannot starve, and what that costs.

<details><summary>Solution</summary>

Add a flag or counter of **waiting writers**: when a writer is waiting, new readers must wait too, even though readers are currently inside. Readers already inside finish, the writer runs, and then the waiting readers are released (alternating batches, or a FIFO queue of requests for full fairness). The cost: less concurrency (readers briefly blocked behind a writer) and a slightly more complex lock, and with a pure writer-preference rule readers could starve instead, so alternate or use arrival order.
</details>

### Exercise 6 — design: counting with many threads, no lock (hard)

You need a statistic counter incremented by 16 threads millions of times per second. A single lock-protected counter is slow because the threads constantly fight over it. Suggest two designs that reduce contention, and the trade-off of each.

<details><summary>Solution</summary>

- **Per-thread (sharded) counters:** each thread increments its own private counter (no sharing, no lock) and a reader sums them when needed. Very fast writes; reads are slightly stale or need to visit all shards, and the total is only approximate while threads are running. (Java's `LongAdder` does this.)
- **Atomic increment instruction** (`fetch_add`) instead of a lock: no sleeping, no lock, but all threads still hammer the same cache line, so it scales worse than sharding.
- **Batching:** each thread accumulates 1,000 increments locally and adds the total under the lock once: contention drops 1000-fold; the global count lags behind by up to 1,000 per thread.
</details>

## Recap

- A **race condition** is a result that depends on thread timing; `counter += 1` is load, add, store, and 18 of the 20 interleavings of two threads lose an update.
- A correct **critical-section** solution needs **mutual exclusion, progress and bounded waiting**.
- Locks are built from **atomic instructions** (test-and-set, compare-and-swap); **spinlocks** busy-wait for tiny sections, **mutexes** sleep (on Linux through the `futex` system call).
- **Mutex:** one at a time, owned, release on every path. **Semaphore:** a counter of permits, for limiting resources and signalling. **Condition variable:** sleep until a condition on guarded data holds, always in a **`while`** loop. **Monitor:** data, lock and conditions bundled.
- **Producer–consumer** uses `empty`/`full` semaphores plus a mutex, or one mutex and two conditions; in practice use `queue.Queue`. **Readers–writers** allows many readers or one writer and must choose a priority rule.
- Typical failures: **deadlock**, **priority inversion** (fixed by priority inheritance), over-large critical sections, and forgetting that locks must be taken at *every* access.

## Go deeper

- [OSTEP — Locks](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-locks.pdf) — building locks from test-and-set and compare-and-swap, spinning versus sleeping, and futexes.
- [OSTEP — Condition Variables](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-cv.pdf) — the producer–consumer problem, and why the `while` loop is required.
- [OSTEP — Semaphores](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-sema.pdf) — semaphores as locks and as ordering tools, readers–writers and dining philosophers.
- [OSTEP — Common Concurrency Problems](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-bugs.pdf) — a study of real concurrency bugs in large programs, and how to avoid deadlock.
- [Python docs — threading](https://docs.python.org/3/library/threading.html) — `Lock`, `RLock`, `Semaphore`, `Condition` and `Event`, with usage patterns.
- [Linux man page — futex(2)](https://man7.org/linux/man-pages/man2/futex.2.html) — the kernel primitive underneath most Linux locks.

**Next:** [lesson 06 — Deadlocks](06_deadlocks.md).
