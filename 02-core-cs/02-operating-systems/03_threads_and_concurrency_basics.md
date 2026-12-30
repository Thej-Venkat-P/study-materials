# Threads and concurrency basics — many lines of execution inside one process

**02 · Core CS › Operating systems · Lesson 03** · ~80 min · Level: Core · Prerequisites: [lesson 02 — Processes](02_processes.md) · updated: 2026-11-20

## What you'll learn

- Define a **thread** and say what threads of one process **share** and what each keeps **private**.
- Compare threads and processes on creation cost, communication, isolation and failure.
- Distinguish **concurrency** from **parallelism**, and **CPU-bound** from **I/O-bound** work.
- Explain **kernel threads** versus **user threads** and the 1:1, N:1 and M:N models, and say which one Linux and Python use.
- Use a **thread pool** and explain why it beats "one thread per task".
- Predict, from measurements, when `threading` helps in Python and when `multiprocessing` is needed.

## Big picture

A process ([lesson 02](02_processes.md)) is a private flat with its own kitchen, bathroom and bank account. Sometimes one household wants **several people working at once inside the same flat**: one chopping vegetables, one stirring a pot, one answering the door. They share the kitchen and the fridge (cheap, convenient) but must take care not to grab the same knife at the same moment (dangerous). Those people are **threads**.

A **thread** is one independent line of execution inside a process: its own position in the code and its own stack, but the *same* memory, open files and process identity as the other threads of that process.

| Why use threads | Example |
|---|---|
| Keep working while waiting | a web server handles many connections; one thread waiting for a slow client does not stop the others |
| Use several CPU cores for one job | a game engine, a database, a video encoder split work across cores |
| Keep a program responsive | the user interface thread stays free while a background thread loads a file |

| Idea | Where it shows up |
|---|---|
| threads share memory, so they can corrupt it | [lesson 05](05_synchronization.md) (synchronization): locks, semaphores, condition variables |
| threads are what the scheduler actually schedules | [lesson 04](04_cpu_scheduling.md) (CPU scheduling) |
| `threading` vs `multiprocessing` vs `asyncio` in Python | the Python [concurrency lesson](../../01-python/03-advanced/08_concurrency_threads_processes_gil.ipynb) and the [asyncio lesson](../../01-python/03-advanced/09_asyncio.ipynb) |

Demos were run on **Linux, kernel 7.0.0, Python 3.14.4 (default build, GIL enabled), 12 cores**. Timings vary; the *ratios* are the point.

## 1. Threads versus processes

```mermaid
flowchart LR
    subgraph P1["Process with two threads"]
        direction TB
        SH["Shared: code, global data, heap, open files"]
        T1["Thread 1: own registers, own stack"]
        T2["Thread 2: own registers, own stack"]
        T1 --- SH
        T2 --- SH
    end
    subgraph P2["Another process"]
        direction TB
        SH2["Its own code, data, heap, files"]
        T3["Thread 1: own registers, own stack"]
        T3 --- SH2
    end
```

**Reading the diagram:** inside one process the threads meet in the shared box. Between the two processes there is a wall: the kernel's memory protection from [lesson 01](01_what_an_os_does.md).

| | **Process** | **Thread** |
|---|---|---|
| Address space | own, private | shared with the other threads of the process |
| Per-unit state | full PCB, page tables, file table | registers, program counter, **stack**, thread-local storage, signal mask |
| Creation cost | high (copy page tables, set up a new address space) | low |
| Switch cost | higher (change address space, caches and TLB go cold) | lower (same address space) |
| Communication | needs IPC (pipes, sockets, shared memory) | just read and write shared variables |
| Isolation | strong: a crash or bug stays inside | weak: one bad thread can corrupt memory or crash **all** threads |
| Typical use | separate programs, isolation, security | cooperating work on shared data |

### Measured: sharing and creation cost

Do threads really share variables, and processes not? A global counter is incremented by a worker, first run as a thread, then as a forked process:

```python
import threading, multiprocessing as mp

counter = {"n": 0}

def bump():
    counter["n"] += 1
    print("  inside the worker the counter is", counter["n"])

t = threading.Thread(target=bump); t.start(); t.join()
print("after the thread  :", counter["n"])
p = mp.get_context("fork").Process(target=bump); p.start(); p.join()
print("after the process :", counter["n"])
```

```text
  inside the worker the counter is 1
after the thread  : 1
  inside the worker the counter is 2
after the process : 1
```

**What just happened:** the thread changed the shared dictionary, and the main thread sees it (1). The forked process started with a *copy* of the dictionary (the thread had already made it 1), incremented its copy to 2, and exited. The original is still 1, because the child's change was made in a private copy ([lesson 02](02_processes.md)). To get the result back from a process you need IPC; from a thread you just read the variable.

Now the creation cost (average of 300 repetitions, Python on this machine):

```text
thread create + join :     41 us
fork + exit + wait   :    635 us
```

**What just happened:** starting and finishing an empty thread took about **40 µs**; forking and reaping an empty process about **0.6 ms**, roughly **15 times** more. A Python *process* started from scratch (`spawn`) costs tens of milliseconds because a new interpreter must boot. So starting a thread per tiny task is affordable, a process per tiny task is not.

### What a thread looks like to the OS

On Linux, threads are *tasks* that share resources: the `clone()` system call creates a task and lets you choose what is shared (memory, files, signals). A process is just a task that shares nothing; a thread is a task that shares memory. `ps` and the scheduler treat every task alike. We can see them in `/proc`:

```python
import os, threading, time
def show():
    print("in the thread: same pid:", os.getpid() == PID, "| own thread id differs:", threading.get_native_id() != PID)
PID = os.getpid()
t = threading.Thread(target=show); t.start(); t.join()
print("entries in /proc/self/task before:", len(os.listdir("/proc/self/task")))
ts = [threading.Thread(target=time.sleep, args=(0.3,)) for _ in range(3)]
for x in ts: x.start()
print("entries with 3 sleeping threads  :", len(os.listdir("/proc/self/task")))
for x in ts: x.join()
```

```text
in the thread: same pid: True | own thread id differs: True
entries in /proc/self/task before: 1
entries with 3 sleeping threads  : 4
```

**What just happened:** from inside the new thread `os.getpid()` still returns the *process* id (threads share the identity), but the kernel gave the thread its own task id (`get_native_id()`). `/proc/self/task` has one entry per kernel thread: 1 for the main thread, 4 once three more are running. So Python threads are **real kernel threads**, each schedulable on its own core.

## 2. Concurrency versus parallelism

- **Concurrency** is *dealing with* many things at once: several tasks are in progress and their execution overlaps in time. One CPU can do it by switching quickly ([lesson 02](02_processes.md)).
- **Parallelism** is *doing* many things at once: two or more instructions execute at the very same instant on different cores.

A chef alone in a kitchen, switching between the soup and the oven, is **concurrent**. Two chefs each cooking a dish are **parallel** (and concurrent). Concurrency is about *structure*; parallelism is about *execution*. Threads give you concurrency always, and parallelism if the machine has several cores and nothing stops the threads from running together.

## 3. CPU-bound versus I/O-bound

How much a thread helps depends on what it spends its life doing:

| | **CPU-bound** | **I/O-bound** |
|---|---|---|
| Time spent | computing: loops, maths, compression, model training | **waiting**: disk, network, database, user input |
| CPU while waiting | 100% busy | idle: the thread is *blocked* ([lesson 02](02_processes.md)) |
| More threads help if… | there are **more cores** and the threads really run in parallel | almost always: while one waits, another runs |
| Limit | number of cores | latency and the other side's capacity |

An I/O-bound thread is mostly in the **Waiting** state; the OS gives the CPU to another thread, so overlapping many waits costs almost nothing. A CPU-bound thread never waits, so 8 threads on 4 cores simply take turns.

## 4. Kernel threads and user threads

Who manages a thread? There are two answers, and the difference matters:

- **Kernel-level threads**: the OS kernel knows about each thread and schedules it. A blocking system call blocks only that thread; threads run in parallel on different cores. Creating one costs a system call.
- **User-level threads** (green threads, coroutines, fibers): a library or language runtime in user space does the switching, in a few nanoseconds, with no system call; the kernel sees only the one kernel thread that hosts them. They cannot use several cores on their own, and a blocking system call can stall *all* of them.

How user threads are mapped onto kernel threads gives three **models**:

| Model | Mapping | Pros | Cons | Examples |
|---|---|---|---|---|
| **N : 1** | many user threads on one kernel thread | very cheap switching | no parallelism; one blocking call stalls everyone | early green threads, Python `asyncio` tasks (one event-loop thread) |
| **1 : 1** | each thread is a kernel thread | true parallelism, blocking is local | each thread costs kernel memory and a system call to create | **Linux** (NPTL), Windows, macOS; **Python `threading`**; Java platform threads |
| **M : N** | M user threads multiplexed onto N kernel threads | cheap and parallel | complex runtime | **Go goroutines**, Erlang processes, Java virtual threads (since Java 21), Rust async runtimes |

The 1:1 model won on mainstream OSes because it is simple and robust. When a program needs *hundreds of thousands* of concurrent tasks (a chat server), kernel threads are too heavy: each needs a stack (8 MiB of address space by default here: `ulimit -s` reported 8192 KiB) and a kernel structure, so people use M:N runtimes or event loops. That is the idea behind `asyncio`, covered in Python lesson 09.

How cheap are kernel threads really? Starting and joining 2,000 threads that each sleep 10 ms took **0.11 s** in Python on this machine, so a few thousand threads are fine; a million are not.

## 5. Thread pools

Creating a thread per task has two problems: each costs ~40 µs and a stack, and unbounded creation can exhaust memory (a burst of 100,000 requests would mean 100,000 threads, all fighting for the CPU). A **thread pool** keeps a fixed number of worker threads alive and gives them tasks from a queue:

```mermaid
flowchart LR
    C["Callers submit tasks"] --> Q["Task queue"]
    Q --> W1["Worker thread 1"]
    Q --> W2["Worker thread 2"]
    Q --> W3["Worker thread 3"]
    W1 --> R["Results, futures"]
    W2 --> R
    W3 --> R
```

**Reading the diagram:** the number of workers is fixed, so the load is bounded; extra tasks wait in the queue instead of creating more threads. Each submitted task returns a **future**, a placeholder for the result that the caller can wait on. The queue is shared by several threads, so it has to be thread-safe: it is the producer-consumer pattern that [lesson 05](05_synchronization.md) builds.

Choosing the pool size: for **I/O-bound** work the pool can be much larger than the number of cores (the threads mostly wait); a common starting point is a few dozen. For **CPU-bound** work a pool larger than the number of cores gives no more speed and only adds switching. Python's `concurrent.futures.ThreadPoolExecutor` and `ProcessPoolExecutor` implement this.

## 6. Measured: threads versus processes in Python

CPython has a **global interpreter lock (GIL)**: only one thread at a time may execute Python bytecode. (Python 3.13 added an optional "free-threaded" build without it, and Python 3.14 officially supports that build, but the default build you get from most installers still has the GIL. These measurements are for the default build: `sys._is_gil_enabled()` was `True`.) Threads can still overlap when one is *waiting*, because a blocked thread releases the GIL.

We time four jobs of pure Python arithmetic (CPU-bound), and eight 0.2-second waits (I/O-bound, `time.sleep` stands in for a network call):

```python
def cpu(n):                      # pure-Python arithmetic: needs the CPU all the time
    s = 0
    for i in range(n):
        s += i * i
    return s

def io(_):                       # waits for something slow
    time.sleep(0.2)
```

Run serially, with a `ThreadPoolExecutor`, and with a `ProcessPoolExecutor` (workers already started):

| Task | Serial | 4 / 8 threads | 4 processes |
|---|---|---|---|
| **CPU-bound**: 4 jobs of 3,000,000 loop steps | 0.32 s | **0.33 s** (no gain) | **0.13 s** (2.5× faster) |
| **I/O-bound**: 8 waits of 0.2 s | 1.60 s | **0.20 s** (8× faster) | not measured |

*(Setup: 12-core Linux laptop, Python 3.14.4, default build; each configuration timed once after a warm-up, repeated runs agreed within ±0.03 s. Your numbers will differ; the pattern should not.)*

**What just happened:** for CPU-bound work **four threads were no faster than one** (0.33 s versus 0.32 s): the GIL let only one run Python at a time, and the switching cost a little extra. Four processes, each with its own interpreter and GIL, ran on four cores and finished in 0.13 s. (Ideal would be 0.08 s; starting and feeding the workers costs the rest.) For I/O-bound work the picture reverses: eight threads overlapped their waits and finished in 0.20 s, the time of *one* wait, an 8-fold speed-up, because a sleeping thread releases the GIL.

Rule of thumb for Python: **I/O-bound → threads or asyncio; CPU-bound → processes** (or native extensions such as NumPy that release the GIL, or a free-threaded build). In languages without a GIL (C, Java, Go, Rust) threads give CPU parallelism directly. The full Python story is in the [concurrency lesson](../../01-python/03-advanced/08_concurrency_threads_processes_gil.ipynb).

Fork note (continued from [lesson 02](02_processes.md)): in Python 3.14 the default start method of `multiprocessing` on Linux is **`forkserver`**, not `fork`, because forking a process that already has threads can leave locks permanently held in the child ([docs](https://docs.python.org/3/library/multiprocessing.html#contexts-and-start-methods)). The timing script requested `fork` explicitly to keep the worker start-up cheap.

## 7. The price of sharing

Sharing memory is what makes threads handy and what makes them dangerous. Two threads doing `counter += 1` on a shared counter can **lose updates**: each reads the old value, adds one and writes back, and the second write overwrites the first. Such an outcome, which depends on how the threads interleave, is a **race condition**. It is not hypothetical: [lesson 05](05_synchronization.md) enumerates all the interleavings and shows real lost updates, then fixes them with locks, semaphores and condition variables.

Other thread-specific hazards: a thread that crashes (a null pointer, an out-of-memory error) takes the **whole process** with it; **deadlock** ([lesson 06](06_deadlocks.md)) when threads wait for each other's locks; and **thread-unsafe libraries** (code not written for concurrent calls). A safe default: share as little as possible, communicate through thread-safe queues, and protect what remains with locks.

## Visualize it

When does each tool win? A decision path for a Python (GIL) program:

```mermaid
flowchart TD
    S["A job with many independent tasks"] --> Q1{"Do the tasks mostly wait on I/O?"}
    Q1 -->|"yes"| Q2{"How many tasks at once?"}
    Q2 -->|"dozens to a few thousand"| A["Thread pool: simple and fast enough"]
    Q2 -->|"tens of thousands or more"| B["asyncio event loop: one thread, user-level tasks"]
    Q1 -->|"no, they compute"| Q3{"Is the work inside NumPy, PyTorch or another native library that releases the GIL?"}
    Q3 -->|"yes"| C["Threads can work; check CPU use"]
    Q3 -->|"no, pure Python"| D["Process pool, or a free-threaded Python build"]
```

**Reading the diagram:** the first question is always *what are the tasks waiting for?* If it is the outside world, you want cheap overlap (threads or an event loop); if it is the CPU, you want more CPUs (processes), because threads under the GIL cannot add any.

## Common mistakes

- **Using threads to speed up CPU-bound pure Python.** With the GIL they run one at a time (0.33 s versus 0.32 s above). Use processes, or move the loop into NumPy or another native library.
- **Saying "more threads is always faster".** Past the number of cores, CPU-bound work gains nothing and pays for switching; past a few thousand threads, memory and scheduling overhead dominate. Size pools on purpose.
- **Confusing concurrency with parallelism.** Concurrency means overlapping *progress* (possible on one core); parallelism needs several cores. A program can be concurrent without being parallel.
- **Sharing mutable data between threads without protection.** `counter += 1` is three steps (load, add, store) and is not atomic. [Lesson 05](05_synchronization.md) shows how to make it safe; until then, assume every shared variable needs a lock or a queue.
- **Creating a thread for every task.** It works for ten tasks and fails for a million. Use a pool, so the number of threads stays bounded.
- **Calling `fork` in a program that already uses threads.** The child contains only the forking thread, and locks held by other threads stay locked for ever. Use `spawn` or `forkserver`, or fork before starting threads.
- **Thinking an exception in a thread stops the program.** An uncaught exception ends only *that thread* (Python prints it); the main thread carries on. Check futures' results (`future.result()` re-raises) or join the threads.
- **Assuming user-level threads are always better because they are cheaper.** They give no parallelism on their own and one blocking system call can stall the lot; asyncio code must never call blocking functions in the event loop.

## Interview corner

**Q1. What is the difference between a process and a thread?**

<details><summary>Answer</summary>

A process has its own address space, file table and resources; a thread is a unit of execution *inside* a process. Threads of one process share code, global data, heap and open files, but each has its own registers, program counter and stack. Hence threads are cheaper to create and switch, and communicate through shared memory, but they are not isolated: a bug in one thread can corrupt the data of others or crash the whole process. Processes are isolated and need IPC to communicate.
</details>

**Q2. What do threads of the same process share, and what is private to each?**

<details><summary>Answer</summary>

Shared: code (text), global and static data, heap, open file descriptors, signal handlers, current directory, process id. Private: the stack, the register set and program counter, the thread's own ID, signal mask and thread-local storage, and its scheduling state.
</details>

**Q3. Concurrency versus parallelism?**

<details><summary>Answer</summary>

Concurrency is managing multiple tasks whose lifetimes overlap, possibly by interleaving on a single core; parallelism is executing several tasks at the same instant on multiple cores. Concurrency is a property of the program's structure; parallelism of its execution. Example: an event loop on one thread is concurrent but not parallel; four processes on four cores are both.
</details>

**Q4. Kernel-level versus user-level threads, and the thread models?**

<details><summary>Answer</summary>

Kernel-level threads are created and scheduled by the OS: they run in parallel on several cores and a blocking call blocks only the calling thread, but creating and switching involve the kernel. User-level threads are managed by a runtime library: switching is very cheap, but the kernel sees one thread, so there is no multicore parallelism and a blocking system call can block all. Models: many-to-one (user threads on one kernel thread), one-to-one (each user thread is a kernel thread, as in Linux, Windows, Java platform threads) and many-to-many (goroutines, virtual threads). Most OSes use one-to-one.
</details>

**Q5. Why use a thread pool instead of a new thread per request?**

<details><summary>Answer</summary>

It bounds the number of threads (and so memory use and scheduler load) under bursts of requests, avoids the creation and destruction cost for each task by reusing threads, and gives a natural place to queue work and apply back-pressure. The pool size is chosen from the workload: about the number of cores for CPU-bound work, larger for I/O-bound work.
</details>

**Q6. Why can Python threads not speed up CPU-bound code, and what do you do about it?**

<details><summary>Answer</summary>

CPython's global interpreter lock lets only one thread execute Python bytecode at a time, so CPU-bound threads take turns on one core. Remedies: use processes (`multiprocessing`, `ProcessPoolExecutor`), use libraries whose C code releases the GIL (NumPy, many compression and I/O functions), or use a free-threaded build of Python 3.13+ (officially supported since 3.14). For I/O-bound code threads are fine because a blocked thread releases the GIL.
</details>

**Q7. Is a multi-threaded program always faster than a single-threaded one?**

<details><summary>Answer</summary>

No. Thread creation and switching cost time; synchronisation (locks) serialises the protected parts; contention and cache effects can make it slower; and the speed-up is limited by the part that must stay sequential (Amdahl's law: if 10% of the work is serial, 100 cores give at most about 9× speed-up). A multi-threaded program is also harder to write and debug (races, deadlocks). Measure first.
</details>

## Exercises

### Exercise 1 — shared or private? (easy)

For each item say whether threads of one process **share** it or each have their **own**: (a) a global list; (b) a local variable inside a function; (c) the open file descriptor 3; (d) the program counter; (e) the heap.

<details><summary>Solution</summary>

(a) shared; (b) own (it lives on the thread's stack); (c) shared (one file table per process); (d) own; (e) shared. That is why a pointer to a heap object can be passed between threads, and a pointer to another thread's *local variable* is dangerous.
</details>

### Exercise 2 — choose the tool (easy)

For each job, choose threads, processes or asyncio, and give a one-line reason: (a) downloading 200 web pages; (b) resizing 10,000 images with pure-Python code; (c) a chat server holding 50,000 idle connections; (d) a pandas computation that the library runs inside its C code.

<details><summary>Solution</summary>

(a) **Threads** (or asyncio): I/O-bound, a few hundred waits to overlap. (b) **Processes**: CPU-bound pure Python, and the GIL blocks thread parallelism. (c) **asyncio** (or an M:N runtime): 50,000 kernel threads would cost too much memory; an idle connection needs only a small object. (d) **Threads** can work if the library releases the GIL; otherwise measure. (Many NumPy operations do.)
</details>

### Exercise 3 — predict the timing (medium)

A function takes 0.5 s of pure Python CPU work. You run 6 calls (a) serially, (b) in a pool of 6 threads and (c) in a pool of 6 processes on a machine with 8 cores. Estimate the three times, ignoring start-up costs. Then repeat for a function that does `time.sleep(0.5)` instead.

<details><summary>Solution</summary>

CPU-bound: serial ≈ **3.0 s**; 6 threads ≈ **3.0 s** (GIL: no gain, maybe slightly worse); 6 processes ≈ **0.5 s** (6 ≤ 8 cores, so all run in parallel, plus a little start-up). Sleep: serial **3.0 s**; threads **≈ 0.5 s** (waits overlap); processes **≈ 0.5 s** too, but with more start-up cost and memory than necessary.
</details>

### Exercise 4 — size a thread pool (medium)

A service handles requests that each spend 20 ms computing and 180 ms waiting on a database. The server has 4 cores. How many threads are needed to keep the 4 cores busy? Use the ratio of total time to compute time.

<details><summary>Solution</summary>

Each request is 200 ms total of which 20 ms is CPU, so one thread uses 10% of a core. To saturate 4 cores you need about **4 × (200 / 20) = 40 threads**. This is the classic sizing formula threads ≈ cores × (1 + wait time / compute time) = 4 × (1 + 180/20) = 40. More than that only adds queueing; the database may become the limit first.
</details>

### Exercise 5 — find the bug (hard)

A program starts a pool of threads, then calls `os.fork()` to run a helper, and the helper sometimes hangs forever the first time it logs a message. Explain the likely cause and two ways to avoid it.

<details><summary>Solution</summary>

`fork` copies only the calling thread. If another thread held a lock at that instant (the logging module's lock, a memory-allocator lock), the child gets a copy of the locked lock but not the thread that would release it, so the child blocks forever when it tries to take it. **Fixes:** start helpers with `spawn`/`forkserver` (a fresh interpreter, the default for `multiprocessing` in Python 3.14), or fork *before* creating any threads (for example create the helper process at program start), or `exec` right after the fork so that no inherited locks are used. In C, use `pthread_atfork` handlers or avoid forking in multithreaded programs.
</details>

## Recap

- A **thread** is a line of execution inside a process: private stack and registers, **shared** code, globals, heap and open files.
- Threads are cheaper to create (≈ 40 µs vs ≈ 0.6 ms for a process in these measurements) and switch, and communicate through shared memory, at the price of weaker isolation and race conditions.
- **Concurrency** = overlapping progress; **parallelism** = simultaneous execution on several cores.
- **I/O-bound** work benefits from many threads even on one core; **CPU-bound** work needs more cores.
- **Kernel threads** are scheduled by the OS (1:1, Linux and Python); **user threads** are cheap but need a runtime and give no multicore parallelism alone; M:N runtimes combine both.
- Use **thread pools** to bound the number of threads and reuse them.
- In default CPython the **GIL** makes threads useless for pure-Python CPU work: 4 threads 0.33 s versus 4 processes 0.13 s; for waiting, 8 threads took 0.20 s versus 1.60 s serial.

## Go deeper

- [OSTEP — Concurrency: An Introduction](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-intro.pdf) — why threads exist, thread creation and the first look at races.
- [OSTEP — Interlude: Thread API](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-api.pdf) — the POSIX thread functions and the rules for using them safely.
- [Python docs — threading](https://docs.python.org/3/library/threading.html) — the standard library's thread objects, including notes on the GIL.
- [Python docs — concurrent.futures](https://docs.python.org/3/library/concurrent.futures.html) — `ThreadPoolExecutor` and `ProcessPoolExecutor`, as used for the timings above.
- [Python docs — Free-threaded CPython](https://docs.python.org/3/howto/free-threading-python.html) — what the optional no-GIL build changes and what it costs.
- [Linux man page — clone(2)](https://man7.org/linux/man-pages/man2/clone.2.html) — how Linux creates both processes and threads from one system call.

**Next:** [lesson 04 — CPU scheduling](04_cpu_scheduling.md).
