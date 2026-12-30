# Operating systems — interview question bank

**02 · Core CS › 02 Operating systems › Interview bank** · 40 questions · Level: Core · updated: 2026-11-20

**How to use this bank.** Forty questions in ten groups, one group per lesson of the track, in lesson order (so earlier groups are the basics and later groups build on them). Cover the answer, say yours out loud as if to an interviewer (aim for 60 to 90 seconds, with one concrete example), then open the answer and compare. Every question ends with the lesson that teaches it; go back there when your answer was thin. Linux details are for Linux (kernel 7.0 at the time of writing); other systems differ in the details but not in the ideas. Worked numbers in the answers (waiting times, address translation) are good to practise on paper.

---

## 1. What an OS does

**Q1. What are the main jobs of an operating system?**

<details><summary>Answer</summary>

It **abstracts** hardware (files instead of disk blocks, processes instead of CPU time slices), **manages resources** (CPU, memory, storage, devices) among competing programs, and **protects** programs from each other and from the user. A one-line summary: it makes one machine look like many private, well-behaved ones.

Lesson: [01 · What an OS does](01_what_an_os_does.md)
</details>

**Q2. What is the difference between user mode and kernel mode, and why does it exist?**

<details><summary>Answer</summary>

The CPU has at least two privilege levels. In **kernel mode** code can execute any instruction and touch any memory or device; in **user mode** it cannot execute privileged instructions and can only reach its own address space. The split protects the kernel and other programs from buggy or malicious code: a user program must ask the kernel to act for it, through a system call.

Lesson: [01 · What an OS does](01_what_an_os_does.md)
</details>

**Q3. What happens when a program calls `read()`? Describe a system call.**

<details><summary>Answer</summary>

The C library puts the call number and arguments in registers and executes a special instruction (`syscall` on x86-64). The CPU switches to kernel mode and jumps to a fixed kernel entry point, which looks up the handler, checks the arguments and permissions, performs the work (possibly blocking the process until data arrives), stores the result and returns to user mode just after the call. Tools such as `strace` show each of these calls.

Lesson: [01 · What an OS does](01_what_an_os_does.md)
</details>

**Q4. What are the differences between an interrupt, an exception and a trap?**

<details><summary>Answer</summary>

An **interrupt** is asynchronous, raised by hardware (a key press, a disk finishing, the timer). An **exception** is synchronous, raised by the instruction being executed (divide by zero, page fault, invalid opcode). A **trap** is a deliberate exception, such as a system call or a breakpoint. All three switch to kernel mode and run a handler found through the interrupt vector table; the timer interrupt is what lets the OS regain control from a running program.

Lesson: [01 · What an OS does](01_what_an_os_does.md)
</details>

## 2. Processes

**Q5. What is the difference between a program and a process?**

<details><summary>Answer</summary>

A program is a passive file on disk (instructions and data). A process is a running instance: the program plus its address space (code, data, heap, stack), its CPU state (registers, program counter) and kernel bookkeeping (open files, PID, state) in the **process control block**. One program can be several processes at once.

Lesson: [02 · Processes](02_processes.md)
</details>

**Q6. Describe the states of a process and the transitions between them.**

<details><summary>Answer</summary>

**New**, **Ready** (waiting for a CPU), **Running**, **Waiting/Blocked** (waiting for I/O or an event) and **Terminated**. Ready to Running when the scheduler dispatches it; Running to Ready when its time slice ends or it is preempted; Running to Waiting when it requests I/O; Waiting to Ready when the event occurs; Running to Terminated when it exits. A process never goes directly from Waiting to Running: it must be scheduled.

Lesson: [02 · Processes](02_processes.md)
</details>

**Q7. Explain `fork()` and `exec()`. Why are they separate calls?**

<details><summary>Answer</summary>

`fork` creates a child that is a copy of the parent (copy-on-write, so cheap) and returns twice: 0 in the child, the child's PID in the parent. `exec` replaces the calling process's program with a new one, keeping the PID. Keeping them separate lets the child adjust things between the two calls (redirect file descriptors, change directory, drop privileges), which is how shells implement pipes and redirection.

Lesson: [02 · Processes](02_processes.md)
</details>

**Q8. What are zombie and orphan processes?**

<details><summary>Answer</summary>

A **zombie** has finished but its parent has not yet called `wait`, so its PCB entry (exit status) remains in the process table; it uses no CPU or memory but a PID slot, and cannot be killed since it is already dead: fix the parent, or kill the parent so `init` adopts and reaps it. An **orphan** is a running process whose parent has exited; the kernel re-parents it to PID 1 (or a subreaper), which reaps it when it ends.

Lesson: [02 · Processes](02_processes.md)
</details>

## 3. Threads and concurrency

**Q9. What is the difference between a process and a thread?**

<details><summary>Answer</summary>

A thread is a unit of execution inside a process. Threads of one process **share** the address space (code, heap, globals), open files and the PID, but each has its **own** stack, registers and program counter. So creating and switching threads is cheaper, and communication is just memory access, but a bug or a race in one thread can corrupt the others. Processes are isolated from each other; threads are not.

Lesson: [03 · Threads and concurrency basics](03_threads_and_concurrency_basics.md)
</details>

**Q10. What is the difference between concurrency and parallelism?**

<details><summary>Answer</summary>

**Concurrency** is dealing with several tasks at once (their lifetimes overlap, possibly interleaved on one CPU); **parallelism** is executing several tasks at the same instant on different CPUs. A single-core machine can be concurrent but not parallel. Concurrency is about structure, parallelism about hardware.

Lesson: [03 · Threads and concurrency basics](03_threads_and_concurrency_basics.md)
</details>

**Q11. Why do Python threads not speed up CPU-bound code, and what do you use instead?**

<details><summary>Answer</summary>

In the standard (GIL) build of CPython only one thread runs Python bytecode at a time, so CPU-bound threads take turns instead of running in parallel (the lesson measures this). They do help I/O-bound work because the GIL is released while waiting. For CPU-bound work use `multiprocessing` or `concurrent.futures.ProcessPoolExecutor`, native libraries that release the GIL (NumPy), or, the free-threaded build (experimental in 3.13, officially supported since 3.14).

Lesson: [03 · Threads and concurrency basics](03_threads_and_concurrency_basics.md)
</details>

**Q12. What is a thread pool and why use one?**

<details><summary>Answer</summary>

A fixed set of worker threads that take tasks from a queue. Creating a thread per task is costly and unbounded (thousands of threads exhaust memory and thrash the scheduler); a pool reuses threads, bounds concurrency and provides back-pressure when the queue fills. Size it by the workload: about the number of cores for CPU-bound work, much larger for I/O-bound work.

Lesson: [03 · Threads and concurrency basics](03_threads_and_concurrency_basics.md)
</details>

## 4. CPU scheduling

**Q13. Define turnaround time, waiting time and response time.**

<details><summary>Answer</summary>

**Turnaround** = completion time − arrival time. **Waiting** = time spent in the ready queue (turnaround − burst). **Response** = time from arrival to the first time on the CPU. Interactive systems care most about response time, batch systems about turnaround and throughput.

Lesson: [04 · CPU scheduling](04_cpu_scheduling.md)
</details>

**Q14. Four jobs arrive together with bursts 6, 8, 7 and 3 ms. Compare the average waiting time of FCFS (in the order given) and SJF.**

<details><summary>Answer</summary>

FCFS order 6, 8, 7, 3: waits 0, 6, 14, 21, average **10.25 ms**. SJF order 3, 6, 7, 8: waits 0, 3, 9, 16, average **7 ms**. SJF is provably optimal for average waiting time (when all jobs are available), but it needs the burst lengths in advance, which are only predicted (for example by exponential averaging), and it can starve long jobs.

Lesson: [04 · CPU scheduling](04_cpu_scheduling.md)
</details>

**Q15. How does the Round Robin time quantum affect performance?**

<details><summary>Answer</summary>

Too large and RR degenerates into FCFS (long waits for short jobs, poor response). Too small and the context-switch overhead dominates (a 1 ms quantum with 0.1 ms switches wastes about 10%). A rule of thumb is that most CPU bursts (about 80%) should be shorter than the quantum. RR gives good response time and fairness but worse average turnaround than SJF.

Lesson: [04 · CPU scheduling](04_cpu_scheduling.md)
</details>

**Q16. What is starvation in scheduling, and how do you prevent it? What does the multilevel feedback queue do?**

<details><summary>Answer</summary>

Starvation is a ready process never getting the CPU, e.g. low-priority jobs behind a constant stream of high-priority ones. **Aging** raises the priority of a job the longer it waits. The **MLFQ** uses several queues with different priorities: new jobs start at the top with a short quantum; a job that uses its whole quantum is demoted (it looks CPU-bound), one that blocks early stays high (looks interactive), and a periodic boost moves everyone back to the top to prevent starvation. It approximates SJF without knowing burst lengths.

Lesson: [04 · CPU scheduling](04_cpu_scheduling.md)
</details>

## 5. Synchronization

**Q17. What is a race condition? Give a small example and a fix.**

<details><summary>Answer</summary>

A bug where the result depends on the timing of threads touching shared data. Two threads run `counter += 1`, which is load, add, store: both can load 0 and both store 1, losing an update. Fix: make the read-modify-write one critical section with a lock (or use an atomic increment).

Lesson: [05 · Synchronization](05_synchronization.md)
</details>

**Q18. What three conditions must a critical-section solution satisfy?**

<details><summary>Answer</summary>

**Mutual exclusion** (at most one thread inside), **progress** (if no one is inside and some want to enter, the choice cannot be postponed indefinitely and threads outside the section cannot block others) and **bounded waiting** (a limit on how many times others can enter before a waiting thread does).

Lesson: [05 · Synchronization](05_synchronization.md)
</details>

**Q19. Mutex, semaphore and condition variable: what is each for?**

<details><summary>Answer</summary>

A **mutex** gives mutual exclusion over a critical section and has an owner. A **semaphore** is a counter of permits: it limits access to N resources, or, started at 0, signals events between threads. A **condition variable** lets a thread sleep until a condition on shared data is true; it is always used with a mutex and the wait is in a `while` loop to guard against spurious or stolen wakeups.

Lesson: [05 · Synchronization](05_synchronization.md)
</details>

**Q20. Explain the producer-consumer problem and how to solve it.**

<details><summary>Answer</summary>

Producers add items to a bounded buffer and consumers remove them; producers must wait when it is full, consumers when it is empty, and buffer access must be exclusive. With semaphores: `empty` (N), `full` (0) and a mutex, acquiring the counting semaphore before the mutex. With a monitor: one lock and two conditions `not_full`, `not_empty`. In practice use a thread-safe queue such as `queue.Queue`.

Lesson: [05 · Synchronization](05_synchronization.md)
</details>

## 6. Deadlocks

**Q21. State the four conditions for deadlock.**

<details><summary>Answer</summary>

Mutual exclusion, hold and wait, no preemption and circular wait. All four must hold at the same time; breaking any one prevents deadlock.

Lesson: [06 · Deadlocks](06_deadlocks.md)
</details>

**Q22. How do you prevent deadlock in real application code?**

<details><summary>Answer</summary>

Break circular wait with a **global lock order** (always take locks in the same order, e.g. sorted by id). Also hold few locks for short times, never call unknown code while holding a lock, use `try_lock` with timeouts and jittered back-off, and prefer higher-level constructs such as queues. In databases, access rows in a consistent order and retry when the engine aborts a transaction as a deadlock victim.

Lesson: [06 · Deadlocks](06_deadlocks.md)
</details>

**Q23. What is a safe state, and how does Banker's algorithm use it?**

<details><summary>Answer</summary>

A state is safe if some order exists in which every process can obtain its maximum remaining need and finish. Banker's algorithm grants a request only if, after pretending to grant it, a safe sequence still exists (found by repeatedly picking a process whose Need is at most Work, then adding its Allocation back to Work). Unsafe does not mean deadlocked, only that deadlock is possible.

Lesson: [06 · Deadlocks](06_deadlocks.md)
</details>

**Q24. Compare deadlock, livelock and starvation. How do the dining philosophers get deadlocked?**

<details><summary>Answer</summary>

Deadlock: blocked in a cycle, no progress. Livelock: running and reacting to each other but making no progress (cured by randomness). Starvation: a thread is never served because of the policy (cured by fairness or aging). The philosophers deadlock when each takes the left fork and waits for the right one; cures are ordering the forks, allowing at most four to sit, or picking up both forks atomically.

Lesson: [06 · Deadlocks](06_deadlocks.md)
</details>

## 7. Memory management

**Q25. Logical versus physical address: who translates, and why?**

<details><summary>Answer</summary>

The program uses logical (virtual) addresses; the **MMU** hardware translates each one to a physical address using tables the OS maintains. This gives each process a private address space (isolation), lets the OS place memory anywhere or move it (flexibility), and lets every program be compiled as if it owned the machine.

Lesson: [07 · Memory management](07_memory_management.md)
</details>

**Q26. Explain internal and external fragmentation and which scheme causes which.**

<details><summary>Answer</summary>

External fragmentation: free memory exists in total but in pieces too small to use, caused by variable-size contiguous allocation. Internal: wasted space inside an allocated unit, caused by fixed-size blocks such as the last partly filled page. Paging has no external fragmentation but some internal fragmentation (about half a page per region on average).

Lesson: [07 · Memory management](07_memory_management.md)
</details>

**Q27. A system uses 4 KiB pages. Translate logical address 10,000 if page 2 is in frame 9.**

<details><summary>Answer</summary>

10,000 / 4096 = 2 remainder 1,808, so page 2, offset 1,808. Frame 9 starts at 9 × 4096 = 36,864, so the physical address is 36,864 + 1,808 = **38,672**.

Lesson: [07 · Memory management](07_memory_management.md)
</details>

**Q28. Why are page tables multi-level, and what does the TLB do?**

<details><summary>Answer</summary>

A flat table for a 48-bit address space would need 2^36 entries per process (512 GiB at 8 bytes), though most addresses are unused. A multi-level tree creates tables only for regions in use. The cost is several memory reads per translation (four on x86-64), which the **TLB**, a small cache of recent page-to-frame translations, hides: with a 98% hit ratio the average access is only a few percent slower than raw memory.

Lesson: [07 · Memory management](07_memory_management.md)
</details>

## 8. Virtual memory

**Q29. What is demand paging and what happens on a page fault?**

<details><summary>Answer</summary>

Pages are loaded only when first touched. A reference to a page whose present bit is clear traps to the kernel; if the address is valid the kernel finds or frees a frame (running page replacement if necessary), reads the page from disk, updates the page table and restarts the faulting instruction. An invalid address instead causes a segmentation fault.

Lesson: [08 · Virtual memory](08_virtual_memory.md)
</details>

**Q30. Compare FIFO, LRU, OPT and Clock page replacement.**

<details><summary>Answer</summary>

FIFO evicts the oldest-loaded page; simple but ignores usage and can show Belady's anomaly. OPT evicts the page needed furthest in the future; optimal but impossible, used as a benchmark. LRU evicts the least recently used; good approximation of OPT for programs with locality but costly to implement exactly. Clock approximates LRU with a reference bit and a rotating hand (second chance).

Lesson: [08 · Virtual memory](08_virtual_memory.md)
</details>

**Q31. What is thrashing, and what is the working-set model?**

<details><summary>Answer</summary>

Thrashing is when processes lack the frames for their active pages, so they fault constantly and CPU utilisation collapses. The working set is the set of pages a process referenced in its last Δ accesses; if the total of all working sets exceeds RAM the system will thrash, so the OS should suspend some processes (or add memory) instead of admitting more. Page-fault-frequency control is a cheaper practical variant.

Lesson: [08 · Virtual memory](08_virtual_memory.md)
</details>

**Q32. What does Linux do when memory runs out, and how can a `malloc` succeed but the process later be killed?**

<details><summary>Answer</summary>

It reclaims clean page cache, writes back dirty pages and swaps out cold anonymous pages; if that is not enough, the OOM killer kills a process chosen by a badness score. Because of overcommit, `malloc` only reserves address space; frames are assigned on first touch (demand paging), so the failure surfaces later as an OOM kill rather than a NULL return.

Lesson: [08 · Virtual memory](08_virtual_memory.md)
</details>

## 9. Storage, file systems and I/O

**Q33. What does an inode hold, and how are directories, hard links and symlinks related to it?**

<details><summary>Answer</summary>

An inode holds a file's metadata (type, owner, permissions, size, timestamps, link count) and where its data is, but not its name. A directory maps names to inode numbers. A hard link is another name for the same inode (the data lives until the link count is zero); a symlink is a separate file containing a path and dangles if the target goes away.

Lesson: [09 · Storage, file systems and I/O](09_storage_file_systems_and_io.md)
</details>

**Q34. What does journaling protect against and what does it not?**

<details><summary>Answer</summary>

It protects the file system's **structure** from a crash in the middle of a multi-step update: changes are written to a log and committed first, then applied; after a crash committed transactions are replayed and partial ones discarded, so no long `fsck` is needed. It does not by itself make your data durable (writes sit in the page cache until flushed) and, depending on the mode (`ordered`, `writeback`), may not protect file contents.

Lesson: [09 · Storage, file systems and I/O](09_storage_file_systems_and_io.md)
</details>

**Q35. Why is `write()` returning not proof that the data is on disk? What do you call to make sure?**

<details><summary>Answer</summary>

`write` copies data into the page cache and marks it dirty; the kernel flushes it later (write-back). A power loss before the flush loses it. `fsync(fd)` (or `fdatasync`) forces the data and the needed metadata to stable storage before returning; for new or renamed files also fsync the directory. The safe pattern to replace a file is: write a temporary file, fsync it, rename it over the old one, fsync the directory.

Lesson: [09 · Storage, file systems and I/O](09_storage_file_systems_and_io.md)
</details>

**Q36. Explain `select`, `poll` and `epoll`. Why is `epoll` used for servers with many connections?**

<details><summary>Answer</summary>

All wait on many file descriptors at once. `select` and `poll` take the whole list on each call and the kernel scans it, so cost grows with the number watched (and `select` is limited to 1024 descriptors). `epoll` stores the interest list in the kernel and returns only ready descriptors, so the cost depends on activity, not on the number of connections. Event loops in nginx, Node.js, Redis and Python's `asyncio` are built on it.

Lesson: [09 · Storage, file systems and I/O](09_storage_file_systems_and_io.md)
</details>

## 10. OS for data and ML engineers

**Q37. Containers versus virtual machines: what is the difference and the trade-off?**

<details><summary>Answer</summary>

A VM runs a full guest OS with its own kernel on virtual hardware under a hypervisor; a container is a process on the host kernel isolated by namespaces and limited by cgroups. Containers start in milliseconds and have almost no overhead but share the host kernel (weaker isolation, same OS family); VMs isolate more strongly but are heavier.

Lesson: [10 · OS for data and ML engineers](10_os_for_data_and_ml_engineers.md)
</details>

**Q38. How do cgroups and namespaces differ, and what happens when a container exceeds its memory limit?**

<details><summary>Answer</summary>

Namespaces control what a process can **see** (PIDs, mounts, network, users, host name); cgroups control what it can **use** (memory, CPU, process count, I/O). When the cgroup reaches `memory.max` and nothing can be reclaimed, the OOM killer kills a process in that cgroup (exit code 137, `OOMKilled` in Kubernetes); other containers are unaffected.

Lesson: [10 · OS for data and ML engineers](10_os_for_data_and_ml_engineers.md)
</details>

**Q39. What do you look at when a Linux job is slow or has been killed?**

<details><summary>Answer</summary>

Check CPU (`top`, load average against core count, `vmstat` run queue), memory (`free` available, `si`/`so`, PSI, biggest RSS), disk (`wa`, `iostat`, processes in state `D`, `df -h` and `df -i`), open files (`lsof`) and the GPU (`nvidia-smi`). For a kill: exit code 137, `dmesg`, and the cgroup's `memory.events`.

Lesson: [10 · OS for data and ML engineers](10_os_for_data_and_ml_engineers.md)
</details>

**Q40. What is the difference between the CUDA version shown by `nvidia-smi` and the one installed in your environment?**

<details><summary>Answer</summary>

`nvidia-smi` shows the highest CUDA version the installed **driver** supports. The CUDA runtime your framework uses is installed separately (in the pip wheel, conda environment or container image) and must be no newer than what the driver supports. The driver lives on the host and is shared by containers; the runtime travels with the image.

Lesson: [10 · OS for data and ML engineers](10_os_for_data_and_ml_engineers.md)
</details>
