# 02.2 · Operating systems

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../../README.md), and every lesson follows the [lesson format](../../README.md#how-lessons-work).

How an operating system runs and isolates programs: processes, threads, CPU scheduling, synchronization, deadlocks, memory and virtual memory, file systems and I/O, and containers for data/ML engineers.

**Prerequisites:** [Python basics](../../01-python/README.md) for the labs.
**Format:** Markdown lessons with mermaid diagrams, plus notebook labs where a simulation helps.

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | What an OS does | Core | markdown | kernel vs user mode; system calls; interrupts; boot overview; essential Linux shell | planned |
| 02 | Processes | Core | markdown | address-space layout; PCB; states (mermaid state diagram); fork/exec/wait (Python `os` demo); context switches; zombies/orphans; IPC overview | planned |
| 03 | Threads and concurrency basics | Core | markdown | threads vs processes; kernel vs user threads; thread pools; threading-vs-multiprocessing timing plot (links to the Python concurrency lesson) | planned |
| 04 | CPU scheduling | Core | markdown + lab | metrics; FCFS/SJF/SRTF/RR/priority/MLFQ; Linux CFS idea | planned |
| 05 | Synchronization | Core | markdown + lab | race conditions; critical sections; mutexes; semaphores; condition variables; monitors; producer–consumer; readers–writers | planned |
| 06 | Deadlocks | Core | markdown | the four conditions; resource-allocation graphs (mermaid); prevention; avoidance (Banker's algorithm lab); detection; dining philosophers; livelock/starvation | planned |
| 07 | Memory management | Core | markdown | logical vs physical addresses; fragmentation; paging, page tables, TLB, multi-level tables; segmentation | planned |
| 08 | Virtual memory | Core | markdown + lab | demand paging; page faults; FIFO/LRU/OPT/Clock; Belady's anomaly; thrashing and working sets | planned |
| 09 | Storage file systems and I/O | Core | markdown | disks vs SSDs; inodes, directories and links; journaling; page cache; I/O models (blocking, non-blocking, select/epoll, async); mmap | planned |
| 10 | OS for data and ML engineers | Core | markdown | containers (namespaces, cgroups) vs VMs; Docker basics; monitoring (top/htop/ps/free/df/lsof); file descriptors and ulimits; GPU/driver basics | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*

## Sources and further study

Links are checked online before the track is marked complete.

- [OSTEP (free OS book)](https://pages.cs.wisc.edu/~remzi/OSTEP/)
- [MIT 6.1810 (xv6)](https://pdos.csail.mit.edu/6.1810/)
