# 02.2 · Operating systems

> **Status: complete (2026-11-20).** All 10 lessons, their 3 labs and the interview bank (40 questions) are written and checked; every lesson follows the [lesson format](../../README.md#how-lessons-work) and links to the next one. Command outputs come from real runs on Linux unless a lesson labels them as examples.

How an operating system runs and isolates programs: processes, threads, CPU scheduling, synchronization, deadlocks, memory and virtual memory, file systems and I/O, and containers for data/ML engineers.

**Prerequisites:** [Python basics](../../01-python/README.md) for the labs.
**Format:** Markdown lessons with mermaid diagrams, plus notebook labs where a simulation helps.

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [What an OS does](01_what_an_os_does.md) | Core | markdown | kernel vs user mode; system calls; interrupts; boot overview; essential Linux shell | ready |
| 02 | [Processes](02_processes.md) | Core | markdown | address-space layout; PCB; states (mermaid state diagram); fork/exec/wait (Python `os` demo); context switches; zombies/orphans; IPC overview | ready |
| 03 | [Threads and concurrency basics](03_threads_and_concurrency_basics.md) | Core | markdown | threads vs processes; kernel vs user threads; thread pools; threading-vs-multiprocessing timing plot (links to the Python concurrency lesson) | ready |
| 04 | [CPU scheduling](04_cpu_scheduling.md) · [lab](04_cpu_scheduling_lab.ipynb) | Core | markdown + lab | metrics; FCFS/SJF/SRTF/RR/priority/MLFQ; Linux CFS idea | ready |
| 05 | [Synchronization](05_synchronization.md) · [lab](05_synchronization_lab.ipynb) | Core | markdown + lab | race conditions; critical sections; mutexes; semaphores; condition variables; monitors; producer–consumer; readers–writers | ready |
| 06 | [Deadlocks](06_deadlocks.md) | Core | markdown | the four conditions; resource-allocation graphs (mermaid); prevention; avoidance (Banker's algorithm lab); detection; dining philosophers; livelock/starvation | ready |
| 07 | [Memory management](07_memory_management.md) | Core | markdown | logical vs physical addresses; fragmentation; paging, page tables, TLB, multi-level tables; segmentation | ready |
| 08 | [Virtual memory](08_virtual_memory.md) · [lab](08_virtual_memory_lab.ipynb) | Core | markdown + lab | demand paging; page faults; FIFO/LRU/OPT/Clock; Belady's anomaly; thrashing and working sets | ready |
| 09 | [Storage file systems and I/O](09_storage_file_systems_and_io.md) | Core | markdown | disks vs SSDs; inodes, directories and links; journaling; page cache; I/O models (blocking, non-blocking, select/epoll, async); mmap | ready |
| 10 | [OS for data and ML engineers](10_os_for_data_and_ml_engineers.md) | Core | markdown | containers (namespaces, cgroups) vs VMs; Docker basics; monitoring (top/htop/ps/free/df/lsof); file descriptors and ulimits; GPU/driver basics | ready |

## Track files

- [`interview.md`](interview.md) — 40 interview questions with collapsible answers, grouped by lesson

## Sources and further study

Links are checked online before the track is marked complete.

- [OSTEP (free OS book)](https://pages.cs.wisc.edu/~remzi/OSTEP/)
- [MIT 6.1810 (xv6)](https://pdos.csail.mit.edu/6.1810/)
