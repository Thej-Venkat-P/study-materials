# Virtual memory — running programs bigger than RAM

**02 · Core CS › Operating systems · Lesson 08** · ~110 min · Level: Core · Prerequisites: [lesson 02 — Processes](02_processes.md), [lesson 07 — Memory management](07_memory_management.md) · updated: 2026-11-20

> **Companion lab:** [`08_virtual_memory_lab.ipynb`](08_virtual_memory_lab.ipynb) — a page-replacement simulator (FIFO, LRU, OPT, Clock), fault-count against frames plots, and Belady's anomaly.

## What you'll learn

- Explain **demand paging** and walk through every step of handling a **page fault**.
- Tell a **minor** fault from a **major** fault, and measure both on Linux.
- Compute the **effective access time** with page faults and see why the fault rate must be tiny.
- Run **FIFO, LRU, OPT and Clock** by hand on a reference string, and explain **Belady's anomaly**.
- Explain **thrashing**, the **working-set model** and **page-fault-frequency** control.
- Read `free`, `vmstat`, swap and memory-pressure data on Linux, and describe the **OOM killer**.

## Big picture

A desk (RAM) holds the papers you are working on; the filing cabinet (disk) holds everything else. You do not need the whole cabinet on the desk, only what you are using now. When you need a paper that is not on the desk, you fetch it, and if the desk is full you put something else back.

**Virtual memory** applies this to programs. [Lesson 07](07_memory_management.md) gave each process a private address space and a page table. Now add one idea: a page-table entry may say **"not present in RAM"**. The page then lives on disk (in the program file or in swap space) and is loaded **only when first touched**. The consequences:

| Benefit | How |
|---|---|
| A program can be **larger than RAM** | only the pages in use need frames |
| **Faster start-up** | a program starts after loading a few pages, not all |
| **More processes** fit at once | each uses only its working set |
| Shared code is **loaded once** | many processes map the same frames |

The price is that a missing page costs **millions of CPU cycles** (disk) instead of nanoseconds (RAM), so the OS must be good at deciding **which pages to keep**. That decision is the subject of this lesson.

## 1. Demand paging and page faults

With **demand paging** the OS loads a page only when the program touches it. The page-table entry's **present bit** ([lesson 07](07_memory_management.md)) is 0 for pages not in RAM. When the program accesses such a page, the MMU **traps** to the kernel: a **page fault**. It is not an error; it is the mechanism.

```mermaid
flowchart TD
    A["Program accesses a virtual address"] --> B{"Present bit set?"}
    B -->|"yes"| Z["Access proceeds, no fault"]
    B -->|"no: trap to the kernel"| C{"Is the address in a valid mapping and the access allowed?"}
    C -->|"no"| X["Segmentation fault: signal SIGSEGV kills the process"]
    C -->|"yes"| D["Find a free frame"]
    D -->|"none free"| E["Page replacement: pick a victim, write it to disk if dirty"]
    E --> F["Read the page from disk into the frame"]
    D -->|"free frame"| F
    F --> G["Update the page table: frame number, present = 1"]
    G --> H["Restart the instruction that faulted"]
```

Steps in prose:

1. The CPU raises a page-fault exception; the hardware saves the faulting address.
2. The kernel checks the address against the process's mappings. Outside any mapping, or a forbidden access (write to read-only): **segmentation fault**.
3. Otherwise it finds a free **frame**. If there is none, it runs a **replacement policy** (section 4) to choose a **victim** page; a victim that was modified (**dirty bit**) must be written out first.
4. It starts the disk read for the page and **blocks the process** (state Waiting, [lesson 02](02_processes.md)); the scheduler runs someone else meanwhile.
5. When the I/O completes, the kernel updates the page table and marks the process Ready.
6. The process **restarts the same instruction**, which now succeeds. The program never knows.

### Minor and major faults

| Kind | Needs disk I/O? | Examples | Cost |
|---|---|---|---|
| **Minor** (soft) | no | first touch of a zero-filled page; a page already in RAM (page cache) but not yet mapped; copy-on-write copy | microseconds |
| **Major** (hard) | yes | a page that must be read from a file or from swap | milliseconds on a disk, ~100 µs on an SSD |

Linux counts both per process. A real experiment: the process allocates 200 MiB of zeroed bytes, then maps 100 MiB of anonymous memory and touches one byte in every 4 KiB page (output from Python 3.14.4 on Linux 7.0.0, 4 KiB pages):

```text
before                       minor faults 1490   major 0
after bytearray(200 MiB)     minor faults 52691  major 0
after mmap(100 MiB), untouched  minor faults 52691
after touching 25600 pages   minor faults 78292
```

**What just happened:** 200 MiB is 51,200 pages, and the counter rose by 51,201 (52,691 − 1,490): **one minor fault per page**, because the kernel hands out zero pages lazily on first touch. The next line is the important one: mapping 100 MiB with `mmap` raised the count by **zero**. The address range exists, but not one frame has been assigned yet. Touching 25,600 pages (100 MiB / 4 KiB) added 25,601 faults, one per page. This is demand paging, visible from a user program. There were no major faults: nothing came from disk.

System-wide counters live in `/proc/vmstat`; on this machine since boot: `pgfault 115634100` (minor and major together), `pgmajfault 8605`, `pswpin 0`, `pswpout 0`. Roughly one fault in 13,000 needed the disk, and nothing was ever swapped.

## 2. The cost of a page fault

Take memory access time `ma = 200 ns` and a page-fault service time of **8 ms** (a hard disk: seek, rotation, transfer, plus kernel work). With fault probability `p`:

**EAT = (1 − p) × 200 ns + p × 8,000,000 ns**

| Fault rate p | EAT | Slow-down |
|---|---|---|
| 0 | 200 ns | 1× |
| 1 in 1,000 (0.1%) | 199.8 + 8,000 ≈ **8,200 ns** | **41×** |
| 1 in 100,000 | 200 + 80 ≈ 280 ns | 1.4× |
| 1 in 400,000 (2.5 × 10⁻⁶) | 200 + 20 = 220 ns | **1.1×** |

**What just happened:** one fault in a thousand accesses makes the machine 41 times slower; to keep the slow-down under 10% the fault rate must be below **one in 400,000** accesses (solve 200 + p × 7,999,800 = 220, giving p ≈ 2.5 × 10⁻⁶). Such a tiny rate is only possible because programs have **locality** (they reuse the pages they touched recently), and because the OS keeps the right pages in RAM. On an SSD the service time is roughly 100 µs, so the same table is 80 times less severe, which is why swapping on SSDs is tolerable and swapping on hard disks was a disaster.

## 3. Copy-on-write and memory-mapped files, again

Two other uses of the same trap, from earlier lessons: **copy-on-write** after `fork` ([lesson 07](07_memory_management.md): the page is present but read-only, a write faults, the kernel copies) and **memory-mapped files** (`mmap`, [lesson 09](09_storage_file_systems_and_io.md): file contents are demand-paged into the address space, so a 20 GB file can be opened in microseconds and only the touched parts are read). Both are "a fault that is not an error".

## 4. Page replacement

When memory is full, a fault needs a frame, so the OS must **evict** a page. The policy decides which. We judge it with a **reference string** (the sequence of page numbers a program touches) and count the **page faults** for a given number of frames.

Reference string: `7 0 1 2 0 3 0 4 2 3 0 3 2 1 2 0 1 7 0 1`, with **3 frames**.

### FIFO: evict the oldest

Keep the pages in the order they were loaded; evict the one that has been in memory longest. Simple, but it ignores use: a page loaded early may be used constantly.

### OPT (Belady's optimal): evict the page not needed for the longest time

Look into the future and evict the page whose next use is farthest away. It gives the **fewest possible faults** for any string, but needs the future, so it is impossible to implement. Its value is as a **yardstick**: "my policy is within 20% of OPT".

### LRU: evict the least recently used

The best practical approximation of OPT, assuming the past predicts the future: evict the page unused for the longest time. Exact LRU needs the order of last use of every page, updated on **every memory access**, which is far too expensive in hardware or software. Real systems approximate it.

### Clock (second chance): cheap LRU

Each frame has a **reference bit**, which the hardware sets whenever the page is used (the **accessed** bit of [lesson 07](07_memory_management.md)). Arrange the frames in a circle with a "hand":

```mermaid
flowchart TD
    A["Page fault, memory full"] --> B["Look at the page under the hand"]
    B --> C{"Reference bit = 1?"}
    C -->|"yes: recently used"| D["Clear the bit to 0, move the hand on: second chance"]
    D --> B
    C -->|"no"| E["Evict this page, load the new one here, set its bit, advance the hand"]
```

A page that is used between two visits of the hand survives; one that is not, goes. Linux uses a more elaborate descendant of this idea (active and inactive lists, and since kernel 6.1 the "multi-generational LRU", MGLRU, which is available as an option; check your kernel's setting before relying on it).

### The results

| Policy | Faults on the string above (3 frames) |
|---|---|
| FIFO | 15 |
| LRU | 12 |
| Clock | 14 |
| OPT | **9** |

These numbers are from the lab's simulator (the lab prints the full hit/fault trace). LRU and OPT are close here; FIFO throws out page 0 repeatedly because it was *loaded* early, although the program keeps using it.

### Belady's anomaly

More frames should mean fewer faults. For **FIFO** it is not always true: on the string `1 2 3 4 1 2 5 1 2 3 4 5` FIFO gets **9 faults with 3 frames but 10 faults with 4 frames**. LRU and OPT never show this, because they are **stack algorithms**: the set of pages in memory with *n* frames is always a subset of the set with *n + 1* frames. FIFO has no such property: with more frames it keeps a different set, not a larger version of the old one. The lab reproduces and plots it.

### Global versus local replacement, and a note on dirty pages

**Global** replacement picks a victim from any process; **local** replacement only from the faulting process's own frames. Global gives better overall use of memory, but one hungry process can steal from the others; local isolates processes but wastes frames of idle ones. Linux uses global reclaim, with cgroup limits ([lesson 10](10_os_for_data_and_ml_engineers.md)) providing local limits where needed. Evicting a **clean** page is free (it can be re-read from its file); evicting a **dirty** page costs a write first, so many policies prefer clean victims.

## 5. Allocation of frames, thrashing and working sets

Each process needs a **minimum** number of frames to run at all (the instruction and its operands must all be present), and beyond that, as many as its current behaviour needs. If a process has **fewer frames than the pages it actively uses**, it faults continually, and spends its time waiting for the disk. This is **thrashing**.

Thrashing can spread like a traffic jam:

1. Memory is overcommitted: processes together need more than the available RAM.
2. Processes fault constantly and wait for I/O; **CPU utilisation falls**.
3. The scheduler (or an older OS policy) sees idle CPU and **starts more processes** to keep it busy.
4. More processes mean even fewer frames each, even more faults. Utilisation falls further.

| Degree of multiprogramming | CPU utilisation |
|---|---|
| low | low (CPU idle while processes do I/O) |
| medium | **high, the peak** |
| beyond the peak | **collapses**: thrashing |

**The working-set model** (Denning, 1968) says: a process at time *t* has a **working set** `WS(t, Δ)`: the set of pages it referenced in the last Δ memory accesses (the window). If the sum of all processes' working-set sizes is more than the available frames, the system will thrash, so the OS should **suspend a process entirely** (swap it out) and give its frames to the others, rather than let all of them crawl. If it is less, there is room to run more processes.

A cheaper practical control is **page-fault frequency (PFF)**: measure each process's fault rate. If it is above an upper threshold, give it more frames; below a lower threshold, take some away; if no frames are left, suspend a process.

In the lab (section 2) the effect is visible: with locality the fault count falls steeply until the number of frames reaches the working-set size (8 pages), then flattens. On Linux you can see memory pressure directly: the file `/proc/pressure/memory` (**PSI**, pressure stall information) reports what percentage of time tasks were stalled waiting for memory:

```text
$ cat /proc/pressure/memory
some avg10=0.00 avg60=0.00 avg300=0.00 total=90
full avg10=0.00 avg60=0.00 avg300=0.00 total=89
```

**What just happened:** `some` is the share of time at least one task was stalled on memory, `full` the share in which *all* non-idle tasks were stalled at once, averaged over 10, 60 and 300 seconds; `total` is the accumulated stall time in microseconds. All zeros: this machine is far from thrashing. On a thrashing machine `avg10` climbs (tens of percent) and the system feels frozen. Tools such as `systemd-oomd` and container platforms use PSI to act before the kernel's out-of-memory killer has to.

## 6. Swap, overcommit and the OOM killer

**Swap** is disk space (a partition or a file) used as the backing store for *anonymous* pages (heap and stack, which have no file of their own). Linux uses it to push rarely used pages out and keep RAM for the page cache and active memory. This machine has an 8 GiB swap file, nothing used:

```text
$ swapon --show
NAME      TYPE SIZE USED PRIO
/swap.img file   8G   0B   -1
$ cat /proc/sys/vm/swappiness
60
```

`swappiness` (0 to 200 in recent kernels, default 60) is the knob for how readily the kernel prefers swapping anonymous memory over dropping file cache. Do not treat swap use as a failure: a few hundred MB of idle pages in swap is healthy. **Heavy swap in and out** (`si` and `so` columns in `vmstat`, [lesson 10](10_os_for_data_and_ml_engineers.md)) is the problem.

**Overcommit.** Linux lets processes **promise** more memory than exists (`malloc` of 100 GB may succeed): pages are only really allocated on first touch (section 1). With `vm.overcommit_memory = 0` (this machine's value, the heuristic mode) obviously absurd requests are refused. The risk: if processes then actually touch more than RAM plus swap, there are no frames left, nothing to evict, and the kernel invokes the **OOM killer**: it scores processes (mainly by memory use, adjustable with `oom_score_adj`), kills the worst offender with SIGKILL, and logs the event in the kernel log (`dmesg`) and the `oom_kill` counter in `/proc/vmstat` (0 on this machine). In a container, the cgroup memory limit triggers the same killer for that cgroup alone, which is what an ML job's mysterious "Killed" message usually is (lesson 10).

Facts that vary by version (as of Linux 7.0, November 2026): the default for `swappiness`, the availability of MGLRU, and the use of **zswap/zram** (compressed swap in RAM) differ between distributions; check `/sys/kernel/mm/` and your distribution's documentation.

## Visualize it

The shape that every replacement policy lives on: faults against frames, for a program with locality.

```mermaid
flowchart LR
    A["Too few frames: thrashing, nearly every access faults"] --> B["Frames reach the working set: faults drop steeply, the knee"]
    B --> C["More frames: diminishing returns, mostly cold faults remain"]
```

**Reading the diagram:** the first region is where systems collapse (the process cannot keep its working set), the knee is the right operating point, and memory beyond it is largely wasted on that process (better used for another process or the page cache). The three zones are the whole story of memory tuning: find the knee for your workload. The lab's first plot draws this curve from real simulation, together with the same curves for FIFO, LRU, Clock and OPT.

## Common mistakes

- **Calling every page fault an error.** Most faults are normal: first touch, copy-on-write, file pages. Only an access outside the mappings or with the wrong permission is fatal.
- **Equating "page fault" with "disk read".** Minor faults need no I/O. Look at **major** faults (`maj_flt`, `pgmajfault`) when diagnosing slowness.
- **Believing swap use means the machine is out of memory.** Idle pages in swap are fine; sustained swap-in and swap-out traffic (and rising PSI) is the sign of trouble. Turning swap off does not give more RAM; it removes the kernel's way of pushing cold pages out.
- **Believing a bigger `malloc` fails when RAM is full.** With overcommit it succeeds and the failure comes later, at touch time, as an OOM kill, not a NULL return.
- **Assuming more frames always reduce faults.** True for LRU and OPT, false for FIFO (Belady's anomaly).
- **Implementing "exact LRU" for a real system.** It needs per-access bookkeeping. Real kernels approximate with reference bits (Clock and its relatives).
- **Adding more processes to a slow machine.** If it is slow because it is thrashing, more processes make it worse. Reduce the number of active processes or the size of each.
- **Confusing virtual size with memory use.** `VSZ` counts mappings that were never touched; resident size (`RSS`) counts frames in use.
- **Forgetting the cost of dirty pages.** A write-heavy workload doubles the I/O on eviction (write the victim, then read the new page).
- **Measuring page-fault timing on a warm cache.** Re-running an experiment after the file is in the page cache turns major faults into minor ones and flatters the result.

## Interview corner

**Q1. What is virtual memory and what are its benefits?**

<details><summary>Answer</summary>

Virtual memory gives each process a large private address space that is mapped onto physical RAM page by page, with pages that are not currently in use kept on disk and brought in on demand. Benefits: programs larger than RAM, isolation between processes, simple relocation and sharing (shared libraries, copy-on-write), faster program start (load only the pages touched), and higher multiprogramming since each process needs only its working set in memory.
</details>

**Q2. Walk through what happens on a page fault.**

<details><summary>Answer</summary>

The MMU finds the present bit clear and traps to the kernel. The kernel checks that the address is mapped and the access allowed (otherwise it sends SIGSEGV). It finds a free frame or runs the replacement policy to evict a victim (writing it first if dirty), starts the disk read, and blocks the process. When the read completes, it updates the page table (frame, present bit) and makes the process ready; the faulting instruction is then restarted and succeeds.
</details>

**Q3. Why is the page-fault rate so critical? Give numbers.**

<details><summary>Answer</summary>

A fault costs milliseconds while a memory access costs nanoseconds. With a 200 ns access and 8 ms fault service, EAT = (1 − p) × 200 + p × 8,000,000 ns, so one fault per 1,000 accesses makes the machine 41 times slower, and keeping the slowdown below 10% needs fewer than one fault per roughly 400,000 accesses. It works only because of locality.
</details>

**Q4. Compare FIFO, LRU, OPT and Clock.**

<details><summary>Answer</summary>

FIFO evicts the page loaded longest ago: trivial but ignores use and can suffer Belady's anomaly. OPT evicts the page whose next use is furthest in the future: provably fewest faults but unimplementable, used as a benchmark. LRU evicts the page unused for the longest time: close to OPT on programs with locality, and a stack algorithm, but needs per-access bookkeeping. Clock approximates LRU with a reference bit per frame and a rotating hand that gives recently used pages a second chance, at almost no cost.
</details>

**Q5. What is Belady's anomaly?**

<details><summary>Answer</summary>

Giving a process more frames can increase its number of faults under some policies. The classic example is FIFO on `1 2 3 4 1 2 5 1 2 3 4 5`: 9 faults with 3 frames and 10 with 4. Stack algorithms such as LRU and OPT cannot show it, since their memory contents with n frames are always a subset of those with n + 1 frames.
</details>

**Q6. What is thrashing, and how do you detect and fix it?**

<details><summary>Answer</summary>

Thrashing is when processes have fewer frames than their working sets and spend most of their time handling page faults, so CPU utilisation collapses; if the OS reacts by admitting more processes it gets worse. Signs: high page-fault and swap-in/out rates, high iowait, rising memory pressure (PSI), low CPU use with sluggish response. Fixes: suspend or kill processes, so the remaining ones fit their working sets (working-set model), control by page-fault frequency, add RAM, or reduce the memory footprint of the workload.
</details>

**Q7. What does Linux do when it runs out of memory?**

<details><summary>Answer</summary>

It first reclaims: drops clean page cache, writes out dirty pages, and swaps out cold anonymous pages. If that is not enough, the **OOM killer** picks a victim by a badness score (largely memory use, adjustable through `oom_score_adj`), sends it SIGKILL and logs the event. Because of overcommit the failure shows up when memory is touched, not at `malloc`. Within a container the cgroup limit triggers the same mechanism for that group only.
</details>

## Exercises

### Exercise 1 — count the faults (easy)

Reference string `1 2 3 1 4 2 5 1`, 3 frames. How many faults does FIFO have? Show the frames after each fault.

<details><summary>Solution</summary>

Start empty. 1 fault [1]; 2 fault [1 2]; 3 fault [1 2 3]; 1 hit; 4 fault, evict oldest = 1 → [2 3 4]; 2 hit; 5 fault, evict 2 → [3 4 5]; 1 fault, evict 3 → [4 5 1]. Faults: 1, 2, 3, 4, 5, 1 = **6 faults** (two hits).
</details>

### Exercise 2 — LRU on the same string (easy)

Same string and 3 frames, now LRU. Compare with FIFO.

<details><summary>Solution</summary>

1 F [1]; 2 F [1 2]; 3 F [1 2 3]; 1 hit (order now 2, 3, 1); 4 F, evict least recently used = 2 → [3 1 4]; 2 F (3 is least recent), evict 3 → [1 4 2]; 5 F, evict 1? Order of use: 1 was used at step 4, 4 at step 5, 2 at step 6, so least recent is 1 → evict 1 → [4 2 5]; 1 F, evict 4 → [2 5 1]. Faults: 3 + 1 (4) + 1 (2) + 1 (5) + 1 (1) = **7 faults**, one more than FIFO on this short string. A policy is not better on every string; LRU wins on strings with locality.
</details>

### Exercise 3 — effective access time (medium)

Memory access 100 ns, page-fault service time 5 ms, fault rate 1 in 20,000 accesses. Find the EAT, and the largest fault rate that keeps the slow-down below 20%.

<details><summary>Solution</summary>

p = 0.00005. EAT = (1 − p) × 100 + p × 5,000,000 = 99.995 + 250 ≈ **350 ns** (3.5× slower).
For 120 ns: 100 + p × (5,000,000 − 100) = 120 → p = 20 / 4,999,900 ≈ **4 × 10⁻⁶**, about one fault per 250,000 accesses.
</details>

### Exercise 4 — spot the minor and the major fault (medium)

For each, say minor or major: (a) a program writes to a freshly `malloc`-ed page for the first time; (b) a program reads a page of a file that was read by another process a second ago; (c) a program touches a page that was swapped out; (d) a child writes to a page shared with its parent after `fork`.

<details><summary>Solution</summary>

(a) **Minor**: a zero page is supplied, no I/O. (b) **Minor**: the data is in the page cache; only the mapping is missing. (c) **Major**: the page must be read from swap. (d) **Minor**: copy-on-write copies a page that is already in RAM.
</details>

### Exercise 5 — working set (hard)

The reference string is `1 2 1 3 2 1 4 5 4 5 4 5 6 4`. Compute the working-set size with window Δ = 4 (the distinct pages among the last 4 references) at the end of the string (after reference 14) and at the end of reference 7. What does the change say about the program?

<details><summary>Solution</summary>

After reference 7 the last four are `3 2 1 4`: working set {1, 2, 3, 4}, size **4**. After reference 14 the last four (references 11 to 14) are `4 5 6 4`: working set {4, 5, 6}, size **3**. The program moves from using pages {1, 2, 3, 4} to {4, 5, 6}: it changes locality (phase change), and in between there is a burst of faults. The OS should give a process roughly its working-set size in frames, and it changes over time.
</details>

### Exercise 6 — design: choose a response (hard)

A server with 16 GiB of RAM shows: CPU 8% busy, 85% iowait, `si` and `so` in `vmstat` both near 40,000 blocks per second, PSI `some avg10` at 60%. Latency is terrible. A teammate proposes "start four more worker processes to use the idle CPU". Evaluate it and propose what to do.

<details><summary>Solution</summary>

The idle CPU is misleading: it is idle because the processes are **waiting for memory I/O**: this is **thrashing**. More workers would take frames from the existing ones and make it worse. Do the opposite: reduce the number of active workers (or their memory use per worker) until the combined working sets fit in RAM, find the biggest consumers (`ps --sort=-rss`, cgroup memory stats), add RAM, or use a smaller model/batch size or a memory-mapped dataset. Check afterwards that PSI and swap traffic have fallen. Longer term, set memory limits per service so that one leaker cannot push the whole machine into thrashing.
</details>

## Recap

- **Demand paging** loads a page on first touch; the present bit is clear until then, and a **page fault** is the controlled trap that loads it.
- **Minor** faults need no disk (first touch, copy-on-write, page cache); **major** faults read from disk and are about 10,000 to 100,000 times slower.
- A fault costs so much that the fault rate must be around **one in hundreds of thousands** of accesses; locality makes that possible.
- **OPT** is the unattainable lower bound, **LRU** the practical ideal, **Clock** its cheap approximation, **FIFO** the naive one that can show **Belady's anomaly**.
- **Thrashing** = too little memory for the working sets; the cure is fewer or smaller processes, not more.
- Linux overcommits, swaps cold anonymous pages and, as a last resort, kills a process with the **OOM killer**.

## Go deeper

- [OSTEP — Beyond Physical Memory: Mechanisms](https://pages.cs.wisc.edu/~remzi/OSTEP/vm-beyondphys.pdf) — swap space, the present bit and the page-fault control flow.
- [OSTEP — Beyond Physical Memory: Policies](https://pages.cs.wisc.edu/~remzi/OSTEP/vm-beyondphys-policy.pdf) — OPT, FIFO, LRU, Clock and thrashing, with workloads.
- [Linux kernel docs — PSI: Pressure Stall Information](https://docs.kernel.org/accounting/psi.html) — the `/proc/pressure` files and how to read them.
- [Linux kernel docs — Multi-Gen LRU](https://docs.kernel.org/admin-guide/mm/multigen_lru.html) — how a modern Linux generalises the Clock idea.
- [Linux kernel docs — Overcommit accounting](https://docs.kernel.org/mm/overcommit-accounting.html) — the three overcommit modes and what each promises.
- [Belady's anomaly (Wikipedia)](https://en.wikipedia.org/wiki/Belady%27s_anomaly) — the original example and the stack-algorithm explanation.

**Next:** [lesson 09 — Storage, file systems and I/O](09_storage_file_systems_and_io.md).
